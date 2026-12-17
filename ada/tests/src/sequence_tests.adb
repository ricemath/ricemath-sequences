with Ada.Strings.Fixed;
with Ada.Strings.Unbounded; use Ada.Strings.Unbounded;
with AUnit.Assertions; use AUnit.Assertions;
with Fixtures; use Fixtures;
with Ricemath_Sequences; use Ricemath_Sequences;
with Ricemath_Sequences.Berlekamp_Massey; use Ricemath_Sequences.Berlekamp_Massey;
with Ricemath_Sequences.Combinatorial; use Ricemath_Sequences.Combinatorial;
with Ricemath_Sequences.Integers; use Ricemath_Sequences.Integers;
--  The rows are exact integers: there is no f32 or f64 bound to apply.
package body Sequence_Tests is

   function Img (V : U128) return String
   is (Ada.Strings.Fixed.Trim (V'Image, Ada.Strings.Both));

   function Img (V : U64) return String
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

   function Parse_List (S : String) return U64_Array is
      Items : U64_Array (1 .. S'Length) := [others => 0];
      Count : Natural := 0;
      First : Positive := S'First + 1;
   begin
      if S = "[]" then
         return Items (1 .. 0);
      end if;
      for I in S'First + 1 .. S'Last loop
         if S (I) = ',' or else S (I) = ']' then
            Count := Count + 1;
            Items (Count) := U64'Value (S (First .. I - 1));
            First := I + 1;
         end if;
      end loop;
      return Items (1 .. Count);
   end Parse_List;

   function Berlekamp_Row (C : Fixture_Case) return Outcome is
      Args : constant String := Field (C, 2);
      Seq  : constant U64_Array := Parse_List (Part (Args, 1));
      Out_C : U64_Array (1 .. Natural'Value (Part (Args, 3))) := [others => 0];
      Work  : U64_Array (1 .. Natural'Value (Part (Args, 4))) := [others => 0];
      R : constant Length_Result :=
        Ricemath_Sequences.Berlekamp_Massey.Berlekamp_Massey (Seq,U64'Value (Part (Args, 2)), Out_C, Work);
      Text : Unbounded_String;
   begin
      if not R.Ok then
         return (Ok => False, Failure => R.Failure);
      end if;
      for I in 1 .. R.Length loop
         Append (Text, (if I = 1 then "" else ",") & Img (Out_C (I)));
      end loop;
      return (Ok => True,
              Value => To_Unbounded_String
                (Ada.Strings.Fixed.Trim (R.Length'Image, Ada.Strings.Both) & ";[" &
                 To_String (Text) & "]"));
   end Berlekamp_Row;

   function Count_Outcome (R : Count_Result) return Outcome
   is (if R.Ok then (Ok => True, Value => To_Unbounded_String (Img (R.Value)))
       else (Ok => False, Failure => R.Failure));

   function Binomial_Row (C : Fixture_Case) return Outcome
   is (Count_Outcome (Binomial (U64'Value (Part (Field (C, 2), 1)),
                                U64'Value (Part (Field (C, 2), 2)))));
   function Catalan_Row (C : Fixture_Case) return Outcome
   is (Count_Outcome (Catalan (U32'Value (Field (C, 2)))));
   function Bell_Row (C : Fixture_Case) return Outcome
   is (Count_Outcome (Bell (U32'Value (Field (C, 2)))));
   function Stirling1_Row (C : Fixture_Case) return Outcome
   is (Count_Outcome (Stirling1 (U32'Value (Part (Field (C, 2), 1)),
                                 U32'Value (Part (Field (C, 2), 2)))));
   function Stirling2_Row (C : Fixture_Case) return Outcome
   is (Count_Outcome (Stirling2 (U32'Value (Part (Field (C, 2), 1)),
                                 U32'Value (Part (Field (C, 2), 2)))));

   procedure Replay (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Data : constant Table := Read ("tests/fixtures/values.tsv");
      function Run_Berlekamp is new Replay_Rows (Berlekamp_Row);
      function Run_Binomial is new Replay_Rows (Binomial_Row);
      function Run_Catalan is new Replay_Rows (Catalan_Row);
      function Run_Bell is new Replay_Rows (Bell_Row);
      function Run_Stirling1 is new Replay_Rows (Stirling1_Row);
      function Run_Stirling2 is new Replay_Rows (Stirling2_Row);
   begin
      --  Given each fixture row, when it is replayed, then the value or the error matches.
      Assert (Run_Berlekamp (Data, "berlekamp_massey").Error_Rows = 4, "bm error rows");
      Assert (Run_Binomial (Data, "binomial").Rows = 127, "binomial rows");
      Assert (Run_Catalan (Data, "catalan").Rows = 83, "catalan rows");
      Assert (Run_Bell (Data, "bell").Rows = 63, "bell rows");
      Assert (Run_Stirling1 (Data, "stirling1").Rows = 128, "stirling1 rows");
      Assert (Run_Stirling2 (Data, "stirling2").Rows = 128, "stirling2 rows");
   end Replay;

   procedure Unit_Ports (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Max : constant U64 := U64'Last;
      R   : Count_Result;
   begin
      --  Port of subtraction_at_boundaries.
      Assert (Sub_Mod (0, 0, 2) = 0 and then Sub_Mod (0, 1, 2) = 1, "sub_mod 2");
      Assert (Sub_Mod (Max - 2, Max - 3, Max) = 1, "sub_mod high");
      Assert (Sub_Mod (1, Max - 1, Max) = 2, "sub_mod wrap");
      --  Port of band_checks_domain_before_special_cases.
      R := Stirling_Band (65_536, 0, False);
      Assert (not R.Ok and then R.Failure.Kind = Invalid_Input
              and then R.Failure.Name (1 .. R.Failure.Name_Last) = "n", "domain first");
      R := Stirling_Band (65_535, 65_535, True);
      Assert (R.Ok and then R.Value = 1, "diagonal");
      R := Stirling_Band (65_535, 1, False);
      Assert (R.Ok and then R.Value = 1, "second kind k = 1");
      Assert (not Stirling_Band (37, 2, True).Ok, "first kind width");
      Assert (not Stirling_Band (130, 2, False).Ok, "second kind width");
   end Unit_Ports;

end Sequence_Tests;
