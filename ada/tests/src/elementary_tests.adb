with Ada.Strings.Fixed;
with Ada.Strings.Unbounded; use Ada.Strings.Unbounded;
with AUnit.Assertions; use AUnit.Assertions;
with Fixtures; use Fixtures;
with Ricemath_Sequences; use Ricemath_Sequences;
with Ricemath_Sequences.Combinatorial; use Ricemath_Sequences.Combinatorial;
with Ricemath_Sequences.Elementary; use Ricemath_Sequences.Elementary;
with Ricemath_Sequences.Euler_Transform;
with Ricemath_Sequences.Fibonacci;
with Ricemath_Sequences.Integers; use Ricemath_Sequences.Integers;

package body Elementary_Tests is

   package Fib renames Ricemath_Sequences.Fibonacci;
   package Euler renames Ricemath_Sequences.Euler_Transform;

   function Img (V : U128) return String
   is (Ada.Strings.Fixed.Trim (V'Image, Ada.Strings.Both));

   function Img (V : Euler.I128) return String
   is (Ada.Strings.Fixed.Trim (V'Image, Ada.Strings.Both));

   --  The Index-th part of S, split at ';'.
   function Part (S : String; Index : Positive) return String is
      First : Positive := S'First;
      Count : Positive := 1;
   begin
      for I in S'Range loop
         if S (I) = ';' then
            if Count = Index then
               return S (First .. I - 1);
            end if;
            Count := Count + 1;
            First := I + 1;
         end if;
      end loop;
      return (if Count = Index then S (First .. S'Last) else "");
   end Part;

   function Parse_List (S : String) return Euler.I128_Array is
      Items : Euler.I128_Array (1 .. S'Length) := [others => 0];
      Count : Natural := 0;
      First : Positive := S'First + 1;
   begin
      for I in S'First + 1 .. S'Last loop
         if (S (I) = ',' or else S (I) = ']') and then I > First then
            Count := Count + 1;
            Items (Count) := Euler.I128'Value (S (First .. I - 1));
            First := I + 1;
         end if;
      end loop;
      return Items (1 .. Count);
   end Parse_List;

   function Count_Outcome (R : Count_Result) return Outcome
   is (if R.Ok then (Ok => True, Value => To_Unbounded_String (Img (R.Value)))
       else (Ok => False, Failure => R.Failure));

   function Arg (C : Fixture_Case; I : Positive) return String
   is (Part (Field (C, 2), I));

   function Factorial_Row (C : Fixture_Case) return Outcome
   is (Count_Outcome (Factorial (U32'Value (Arg (C, 1)))));
   function Double_Row (C : Fixture_Case) return Outcome
   is (Count_Outcome (Double_Factorial (U32'Value (Arg (C, 1)))));
   function Sub_Row (C : Fixture_Case) return Outcome
   is (Count_Outcome (Subfactorial (U32'Value (Arg (C, 1)))));
   function Polygonal_Row (C : Fixture_Case) return Outcome
   is (Count_Outcome (Polygonal (U32'Value (Arg (C, 1)), U64'Value (Arg (C, 2)))));
   function Pyramidal_Row (C : Fixture_Case) return Outcome
   is (Count_Outcome (Pyramidal (U32'Value (Arg (C, 1)), U64'Value (Arg (C, 2)))));
   --  The u64 replay: a value above u64 is an overflow of that type.
   function Narrow (O : Outcome) return Outcome is
   begin
      if O.Ok and then Length (O.Value) > 0
        and then U128'Value (To_String (O.Value)) > U128 (U64'Last)
      then
         return (Ok => False, Failure => Overflow_Error (""));
      end if;
      return O;
   end Narrow;
   function Factorial_Row_64 (C : Fixture_Case) return Outcome
   is (Narrow (Factorial_Row (C)));
   function Double_Row_64 (C : Fixture_Case) return Outcome
   is (Narrow (Double_Row (C)));
   function Sub_Row_64 (C : Fixture_Case) return Outcome
   is (Narrow (Sub_Row (C)));
   function Polygonal_Row_64 (C : Fixture_Case) return Outcome
   is (Narrow (Polygonal_Row (C)));
   function Pyramidal_Row_64 (C : Fixture_Case) return Outcome
   is (Narrow (Pyramidal_Row (C)));
   function Poly_Index_Row (C : Fixture_Case) return Outcome is
      R : constant Index_Result :=
        Polygonal_Index (U32'Value (Arg (C, 1)), U64'Value (Arg (C, 2)));
   begin
      if not R.Ok then
         return (Ok => False, Failure => R.Failure);
      end if;
      return (Ok => True, Value => To_Unbounded_String
                (if R.Found then Img (U128 (R.Index)) else "none"));
   end Poly_Index_Row;
   function Fibonacci_Row (C : Fixture_Case) return Outcome
   is (Count_Outcome (Fib.Fibonacci (U32'Value (Arg (C, 1)))));
   function Lucas_Row (C : Fixture_Case) return Outcome
   is (Count_Outcome (Fib.Lucas (U32'Value (Arg (C, 1)))));
   function Fibonacci_Row_64 (C : Fixture_Case) return Outcome
   is (Narrow (Fibonacci_Row (C)));
   function Lucas_Row_64 (C : Fixture_Case) return Outcome
   is (Narrow (Lucas_Row (C)));
   function Fib_Index_Row (C : Fixture_Case) return Outcome is
      R : constant Fib.Index_Result := Fib.Fibonacci_Index (U128'Value (Arg (C, 1)));
   begin
      return (Ok => True, Value => To_Unbounded_String
                (if R.Found then Img (U128 (R.Index)) else "none"));
   end Fib_Index_Row;

   function Fib_Into_Row (C : Fixture_Case) return Outcome is
      Buf  : Fib.U128_Array (1 .. Natural'Value (Arg (C, 1))) := [others => 0];
      R    : constant Fib.Fill_Result := Fib.Fibonacci_Into (Buf);
      Text : Unbounded_String;
   begin
      if not R.Ok then
         return (Ok => False, Failure => R.Failure);
      end if;
      for I in Buf'Range loop
         Append (Text, (if I = 1 then "" else ",") & Img (Buf (I)));
      end loop;
      return (Ok => True, Value => "[" & Text & "]");
   end Fib_Into_Row;

   function Euler_Row (C : Fixture_Case; Inverse : Boolean) return Outcome is
      Input : constant Euler.I128_Array := Parse_List (Arg (C, 1));
      Buf   : Euler.I128_Array (1 .. Natural'Value (Arg (C, 2))) := [others => 0];
      Work  : Euler.I128_Array (1 .. Natural'Value (Arg (C, 3))) := [others => 0];
      R     : constant Euler.Status :=
        (if Inverse then Euler.Inverse_Euler_Transform (Input, Buf, Work)
         else Euler.Euler_Transform (Input, Buf, Work));
      Text  : Unbounded_String;
   begin
      if not R.Ok then
         return (Ok => False, Failure => R.Failure);
      end if;
      for I in 1 .. Input'Length loop
         Append (Text, (if I = 1 then "" else ",") & Img (Buf (I)));
      end loop;
      return (Ok => True, Value => "[" & Text & "]");
   end Euler_Row;

   function Forward_Row (C : Fixture_Case) return Outcome
   is (Euler_Row (C, False));
   function Inverse_Row (C : Fixture_Case) return Outcome
   is (Euler_Row (C, True));

   procedure Replay (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Data : constant Table := Read ("tests/fixtures/values.tsv");
      function Run_Factorial is new Replay_Rows (Factorial_Row);
      function Run_Factorial_64 is new Replay_Rows (Factorial_Row_64);
      function Run_Double is new Replay_Rows (Double_Row);
      function Run_Double_64 is new Replay_Rows (Double_Row_64);
      function Run_Sub is new Replay_Rows (Sub_Row);
      function Run_Sub_64 is new Replay_Rows (Sub_Row_64);
      function Run_Polygonal is new Replay_Rows (Polygonal_Row);
      function Run_Polygonal_64 is new Replay_Rows (Polygonal_Row_64);
      function Run_Pyramidal is new Replay_Rows (Pyramidal_Row);
      function Run_Pyramidal_64 is new Replay_Rows (Pyramidal_Row_64);
      function Run_Poly_Index is new Replay_Rows (Poly_Index_Row);
      function Run_Fibonacci is new Replay_Rows (Fibonacci_Row);
      function Run_Fibonacci_64 is new Replay_Rows (Fibonacci_Row_64);
      function Run_Lucas is new Replay_Rows (Lucas_Row);
      function Run_Lucas_64 is new Replay_Rows (Lucas_Row_64);
      function Run_Fib_Index is new Replay_Rows (Fib_Index_Row);
      function Run_Fib_Into is new Replay_Rows (Fib_Into_Row);
      function Run_Forward is new Replay_Rows (Forward_Row);
      function Run_Inverse is new Replay_Rows (Inverse_Row);
      Max : constant String := U64_Max;
   begin
      --  Given each fixture row, when it is replayed in u128 and in u64
      --  (the type limit), then the value or the error kind and name match.
      Assert (Run_Factorial (Data, "factorial").Rows = 43, "factorial");
      Assert (Run_Factorial_64 (Data, "factorial", Max).Rows = 43, "factorial u64");
      Assert (Run_Double_64 (Data, "double_factorial", Max).Rows = 73, "double");
      Assert (Run_Sub_64 (Data, "subfactorial", Max).Rows = 43, "subfactorial");
      Assert (Run_Polygonal_64 (Data, "polygonal", Max).Rows = 110, "polygonal");
      Assert (Run_Pyramidal_64 (Data, "pyramidal", Max).Rows = 110, "pyramidal");
      Assert (Run_Poly_Index (Data, "polygonal_index").Rows = 141, "poly index");
      Assert (Run_Fibonacci_64 (Data, "fibonacci", Max).Rows = 203, "fibonacci");
      Assert (Run_Fibonacci (Data, "fibonacci").Rows = 203, "fibonacci u128");
      Assert (Run_Lucas_64 (Data, "lucas", Max).Rows = 203, "lucas");
      Assert (Run_Fib_Index (Data, "fibonacci_index").Rows = 43, "fib index");
      Assert (Run_Fib_Into (Data, "fibonacci_into").Rows = 10, "fib into");
      Assert (Run_Forward (Data, "euler_transform").Error_Rows = 2, "euler");
      Assert (Run_Inverse (Data, "inverse_euler_transform").Rows = 10, "inverse");
   end Replay;

   procedure Unit_Ports (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Ok   : Boolean;
      N    : constant U128 := 2**33;
      V    : U128;
      Skip : Boolean;
   begin
      --  Port of reduced_products_cover_zero_and_large_factors.
      V := Pairs (0, Ok);
      Assert (Ok and then V = 0, "pairs 0");
      V := Triples (0, Ok);
      Assert (Ok and then V = 0, "triples 0");
      V := Triples (1, Ok);
      Assert (Ok and then V = 0, "triples 1");
      V := Triples (N, Ok);
      Assert (Ok and then V = (N / 2) * (N - 1) * ((N + 1) / 3), "triples big");
      V := Triples (U128'Last, Ok);
      Assert (not Ok, "triples max");
      --  Port of moebius_detects_square_factors_and_parity.
      Assert (Euler.Mu (1) = 1 and then Euler.Mu (2) = -1 and then Euler.Mu (4) = 0
              and then Euler.Mu (6) = 1 and then Euler.Mu (30) = -1 and then Euler.Mu (49) = 0
              and then Euler.Mu (101) = -1, "moebius");
      --  Port of term_stops_at_the_first_overflow.
      V := Fib.Term (0, 1, 186, Ok);
      Assert (Ok and then V > 0, "term 186");
      Assert (Fib.Term (0, 1, 187, Skip) = 0 and then not Skip, "term 187");
      Assert (Fib.Term (0, 1, U32'Last, Skip) = 0 and then not Skip, "term max");
      V := Fib.Term (2, 1, 1, Ok);
      Assert (Ok and then V = 1, "term lucas 1");
   end Unit_Ports;

end Elementary_Tests;
