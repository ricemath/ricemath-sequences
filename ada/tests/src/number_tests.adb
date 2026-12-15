with Ada.Strings.Fixed;
with Ada.Strings.Unbounded; use Ada.Strings.Unbounded;
with AUnit.Assertions; use AUnit.Assertions;
with Fixtures; use Fixtures;
with Ricemath_Sequences; use Ricemath_Sequences;
with Ricemath_Sequences.Euler_Transform;
with Ricemath_Sequences.Integers; use Ricemath_Sequences.Integers;
with Ricemath_Sequences.Partitions;
with Ricemath_Sequences.Primes; use Ricemath_Sequences.Primes;
--  Is_Prime exists in Integers and Primes; the test names the Primes one.
with Ricemath_Sequences.Transform; use Ricemath_Sequences.Transform;
--  The rows are exact integers: there is no f32 or f64 bound to apply.
package body Number_Tests is

   use type Ricemath_Sequences.Euler_Transform.I128;

   type U128_Array is array (Positive range <>) of U128;

   package Wide is new Ricemath_Sequences.Partitions (U128, U128_Array);
   package Narrow is new Ricemath_Sequences.Partitions (U64, U64_Array);

   function Img (V : U128) return String
   is (Ada.Strings.Fixed.Trim (V'Image, Ada.Strings.Both));

   function Img (V : U64) return String
   is (Ada.Strings.Fixed.Trim (V'Image, Ada.Strings.Both));

   function Img (V : I128) return String
   is (Ada.Strings.Fixed.Trim (V'Image, Ada.Strings.Both));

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

   function Parse_List (S : String) return I128_Array is
      Items : I128_Array (1 .. S'Length) := [others => 0];
      Count : Natural := 0;
      First : Positive := S'First + 1;
   begin
      for I in S'First + 1 .. S'Last loop
         if (S (I) = ',' or else S (I) = ']') and then I > First then
            Count := Count + 1;
            Items (Count) := I128'Value (S (First .. I - 1));
            First := I + 1;
         end if;
      end loop;
      return Items (1 .. Count);
   end Parse_List;

   function List_Text (V : U128_Array) return String is
      Text : Unbounded_String := To_Unbounded_String ("[");
   begin
      for I in V'Range loop
         Append (Text, (if I = V'First then "" else ",") & Img (V (I)));
      end loop;
      return To_String (Text) & "]";
   end List_Text;

   function List_Text (V : U64_Array) return String is
      Text : Unbounded_String := To_Unbounded_String ("[");
   begin
      for I in V'Range loop
         Append (Text, (if I = V'First then "" else ",") & Img (V (I)));
      end loop;
      return To_String (Text) & "]";
   end List_Text;

   function List_Text (V : I128_Array) return String is
      Text : Unbounded_String := To_Unbounded_String ("[");
   begin
      for I in V'Range loop
         Append (Text, (if I = V'First then "" else ",") & Img (V (I)));
      end loop;
      return To_String (Text) & "]";
   end List_Text;

   function Wide_Row
     (C : Fixture_Case; Distinct : Boolean) return Outcome
   is
      Out_V : U128_Array (1 .. Natural'Value (Field (C, 2))) := [others => 0];
      S     : constant Wide.Status :=
        (if Distinct then Wide.Distinct_Partitions_Into (Out_V)
         else Wide.Partitions_Into (Out_V));
   begin
      if not S.Ok then
         return (Ok => False, Failure => S.Failure);
      end if;
      return (Ok => True, Value => To_Unbounded_String (List_Text (Out_V)));
   end Wide_Row;

   function Narrow_Row
     (C : Fixture_Case; Distinct : Boolean) return Outcome
   is
      Out_V : U64_Array (1 .. Natural'Value (Field (C, 2))) := [others => 0];
      S     : constant Narrow.Status :=
        (if Distinct then Narrow.Distinct_Partitions_Into (Out_V)
         else Narrow.Partitions_Into (Out_V));
   begin
      if not S.Ok then
         return (Ok => False, Failure => S.Failure);
      end if;
      return (Ok => True, Value => To_Unbounded_String (List_Text (Out_V)));
   end Narrow_Row;

   function Wide_P (C : Fixture_Case) return Outcome
   is (Wide_Row (C, False));
   function Wide_Q (C : Fixture_Case) return Outcome
   is (Wide_Row (C, True));
   function Narrow_P (C : Fixture_Case) return Outcome
   is (Narrow_Row (C, False));
   function Narrow_Q (C : Fixture_Case) return Outcome
   is (Narrow_Row (C, True));

   function Is_Prime_Row (C : Fixture_Case) return Outcome
   is (Ok    => True,
       Value =>
         To_Unbounded_String
           (if Primes.Is_Prime (U64'Value (Field (C, 2))) then "true" else "false"));

   function Prime_Outcome (R : Prime_Result) return Outcome
   is (if R.Ok then (Ok => True, Value => To_Unbounded_String (Img (R.Value)))
       else (Ok => False, Failure => R.Failure));

   function Next_Row (C : Fixture_Case) return Outcome
   is (Prime_Outcome (Next_Prime (U64'Value (Field (C, 2)))));
   function Prev_Row (C : Fixture_Case) return Outcome
   is (Prime_Outcome (Prev_Prime (U64'Value (Field (C, 2)))));
   function Nth_Row (C : Fixture_Case) return Outcome
   is (Prime_Outcome (Nth_Prime (U32'Value (Field (C, 2)))));

   function Primes_Row (C : Fixture_Case) return Outcome is
      Out_V : U64_Array (1 .. Natural'Value (Field (C, 2))) := [others => 0];
   begin
      Primes_Into (Out_V);
      return (Ok => True, Value => To_Unbounded_String (List_Text (Out_V)));
   end Primes_Row;

   type Transform_Kind is (Binomial, Inverse_Binomial, Mobius, Inverse_Mobius);

   function Transform_Row (C : Fixture_Case; K : Transform_Kind) return Outcome
   is
      A     : constant I128_Array := Parse_List (Part (Field (C, 2), 1));
      Out_V : I128_Array (1 .. Natural'Value (Part (Field (C, 2), 2))) :=
        [others => 0];
      S     : constant Status :=
        (case K is
           when Binomial => Binomial_Transform (A, Out_V),
           when Inverse_Binomial => Inverse_Binomial_Transform (A, Out_V),
           when Mobius => Mobius_Transform (A, Out_V),
           when Inverse_Mobius => Inverse_Mobius_Transform (A, Out_V));
   begin
      if not S.Ok then
         return (Ok => False, Failure => S.Failure);
      end if;
      return
        (Ok => True,
         Value => To_Unbounded_String (List_Text (Out_V (1 .. A'Length))));
   end Transform_Row;

   function Binomial_Row (C : Fixture_Case) return Outcome
   is (Transform_Row (C, Binomial));
   function Inverse_Binomial_Row (C : Fixture_Case) return Outcome
   is (Transform_Row (C, Inverse_Binomial));
   function Mobius_Row (C : Fixture_Case) return Outcome
   is (Transform_Row (C, Mobius));
   function Inverse_Mobius_Row (C : Fixture_Case) return Outcome
   is (Transform_Row (C, Inverse_Mobius));

   procedure Replay (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Data : constant Table := Read ("tests/fixtures/values.tsv");
      function Run_P is new Replay_Rows (Wide_P);
      function Run_Q is new Replay_Rows (Wide_Q);
      function Run_P64 is new Replay_Rows (Narrow_P);
      function Run_Q64 is new Replay_Rows (Narrow_Q);
      function Run_Is_Prime is new Replay_Rows (Is_Prime_Row);
      function Run_Next is new Replay_Rows (Next_Row);
      function Run_Prev is new Replay_Rows (Prev_Row);
      function Run_Primes is new Replay_Rows (Primes_Row);
      function Run_Nth is new Replay_Rows (Nth_Row);
      function Run_Binomial is new Replay_Rows (Binomial_Row);
      function Run_Inv_Binomial is new Replay_Rows (Inverse_Binomial_Row);
      function Run_Mobius is new Replay_Rows (Mobius_Row);
      function Run_Inv_Mobius is new Replay_Rows (Inverse_Mobius_Row);
   begin
      --  Given each fixture row, when it is replayed, then the value or the error matches.
      Assert (Run_P (Data, "partitions_into").Rows = 9, "partitions rows");
      Assert (Run_Q (Data, "distinct_partitions_into").Rows = 9, "distinct rows");
      Assert (Run_P64 (Data, "partitions_into", U64_Max).Type_Overflow_Rows > 0,
              "u64 partition limit");
      Assert (Run_Q64 (Data, "distinct_partitions_into", U64_Max).Rows = 9,
              "u64 distinct rows");
      Assert (Run_Is_Prime (Data, "is_prime").Rows = 215, "is_prime rows");
      Assert (Run_Next (Data, "next_prime").Error_Rows = 2, "next_prime errors");
      Assert (Run_Prev (Data, "prev_prime").Error_Rows = 3, "prev_prime errors");
      Assert (Run_Primes (Data, "primes_into").Rows = 4, "primes_into rows");
      Assert (Run_Nth (Data, "nth_prime").Error_Rows = 1, "nth_prime errors");
      Assert (Run_Binomial (Data, "binomial_transform").Rows = 13, "binomial rows");
      Assert (Run_Inv_Binomial (Data, "inverse_binomial_transform").Rows = 13,
              "inverse binomial rows");
      Assert (Run_Mobius (Data, "mobius_transform").Rows = 13, "mobius rows");
      Assert (Run_Inv_Mobius (Data, "inverse_mobius_transform").Rows = 13,
              "inverse mobius rows");
   end Replay;

   procedure Unit_Ports (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Nine  : U64_Array (1 .. 3) := [others => 9];
      Empty : U128_Array (1 .. 0);
      Walk  : U64_Array (1 .. 6) := [others => 0];
      Sum   : Integer;
   begin
      --  Port of initialization_replaces_contents.
      Assert (Narrow.Partitions_Into (Nine).Ok and then Nine = [1, 1, 2],
              "initialization replaces contents");
      Assert (Wide.Partitions_Into (Empty).Ok, "empty buffer");
      --  Port of addition_checks_both_widths: the error text names the width.
      declare
         Small : U64_Array (1 .. 418);
         Large : U128_Array (1 .. 1460);
         S1    : constant Narrow.Status := Narrow.Partitions_Into (Small);
         S2    : constant Wide.Status := Wide.Partitions_Into (Large);
      begin
         Assert (not S1.Ok and then S1.Failure.Kind = Overflow, "u64 overflow");
         Assert (not S2.Ok and then S2.Failure.Kind = Overflow, "u128 overflow");
      end;
      --  Port of walk_starts_with_two_then_odd_primes.
      Primes_Into (Walk);
      Assert (Walk = [2, 3, 5, 7, 11, 13], "walk");
      --  Port of mu_stops_at_the_square_root.
      Assert (Mobius_Mu (1_000_000_007) = -1, "mu prime");
      Assert (Mobius_Mu (1_000_000_007 * 2) = 1, "mu two primes");
      Assert (Mobius_Mu (1_000_003 * 1_000_003) = 0, "mu square");
      --  Port of mu_inverts_the_constant_one.
      Assert (Mobius_Mu (1) = 1 and then Mobius_Mu (2) = -1
              and then Mobius_Mu (4) = 0 and then Mobius_Mu (6) = 1
              and then Mobius_Mu (30) = -1, "mu small");
      for N in U128 range 1 .. 64 loop
         Sum := 0;
         for D in U128 range 1 .. N loop
            if N mod D = 0 then
               Sum := Sum + Mobius_Mu (D);
            end if;
         end loop;
         Assert (Sum = (if N = 1 then 1 else 0), "mu sum" & N'Image);
      end loop;
   end Unit_Ports;

end Number_Tests;
