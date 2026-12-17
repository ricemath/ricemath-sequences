with Ada.Strings.Fixed;
with Ada.Strings.Unbounded; use Ada.Strings.Unbounded;
with AUnit.Assertions; use AUnit.Assertions;
with Fixtures; use Fixtures;
with Ricemath_Sequences; use Ricemath_Sequences;
with Ricemath_Sequences.Checked_I128; use Ricemath_Sequences.Checked_I128;
with Ricemath_Sequences.Euler_Transform;
with Ricemath_Sequences.Guess; use Ricemath_Sequences.Guess;
with Ricemath_Sequences.Integers; use Ricemath_Sequences.Integers;
with Ricemath_Sequences.Linear_Recurrence; use Ricemath_Sequences.Linear_Recurrence;
--  The rows are exact integers: there is no f32 or f64 bound to apply.
package body Recurrence_Tests is

   use type Ricemath_Sequences.Euler_Transform.I128;

   function Img (V : I128) return String
   is (Ada.Strings.Fixed.Trim (V'Image, Ada.Strings.Both));

   function Img (V : U64) return String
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

   function To_U64 (V : I128_Array) return U64_Array is
      R : U64_Array (1 .. V'Length);
   begin
      for I in R'Range loop
         R (I) := U64 (V (V'First + I - 1));
      end loop;
      return R;
   end To_U64;

   function Arg (C : Fixture_Case; I : Positive) return String
   is (Part (Field (C, 2), I));

   function Guess_Row (C : Fixture_Case) return Outcome is
      Seq   : constant I128_Array := Parse_List (Arg (C, 1));
      Out_C : I128_Array (1 .. Natural'Value (Arg (C, 2))) := [others => 0];
      Work  : U64_Array (1 .. Natural'Value (Arg (C, 3))) := [others => 0];
      R     : constant Guess_Result := Guess_Linear_Recurrence (Seq, Out_C, Work);
      Text  : Unbounded_String;
   begin
      if not R.Ok then
         return (Ok => False, Failure => R.Failure);
      elsif not R.Found then
         return (Ok => True, Value => To_Unbounded_String ("none"));
      end if;
      for I in 1 .. R.Length loop
         Append (Text, (if I = 1 then "" else ",") & Img (Out_C (I)));
      end loop;
      return (Ok => True,
              Value => To_Unbounded_String
                (Ada.Strings.Fixed.Trim (R.Length'Image, Ada.Strings.Both) & ";[" &
                 To_String (Text) & "]"));
   end Guess_Row;

   function Nth_Row (C : Fixture_Case) return Outcome is
      Work : I128_Array (1 .. Natural'Value (Arg (C, 4))) := [others => 0];
      R    : constant Term_Result :=
        Linear_Recurrence_Nth (Parse_List (Arg (C, 1)), Parse_List (Arg (C, 2)),
                               U64'Value (Arg (C, 3)), Work);
   begin
      return (if R.Ok then (Ok => True, Value => To_Unbounded_String (Img (R.Value)))
              else (Ok => False, Failure => R.Failure));
   end Nth_Row;

   function Nth_Mod_Row (C : Fixture_Case) return Outcome is
      Work : U64_Array (1 .. Natural'Value (Arg (C, 5))) := [others => 0];
      R    : constant Mod_Result :=
        Linear_Recurrence_Nth_Mod
          (To_U64 (Parse_List (Arg (C, 1))), To_U64 (Parse_List (Arg (C, 2))),
           U64'Value (Arg (C, 3)), U64'Value (Arg (C, 4)), Work);
   begin
      return (if R.Ok then (Ok => True, Value => To_Unbounded_String (Img (R.Value)))
              else (Ok => False, Failure => R.Failure));
   end Nth_Mod_Row;

   procedure Replay (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Data : constant Table := Read ("tests/fixtures/values.tsv");
      function Run_Guess is new Replay_Rows (Guess_Row);
      function Run_Nth is new Replay_Rows (Nth_Row);
      function Run_Nth_Mod is new Replay_Rows (Nth_Mod_Row);
      G : constant Report := Run_Guess (Data, "guess_linear_recurrence");
      N : constant Report := Run_Nth (Data, "linear_recurrence_nth");
      M : constant Report := Run_Nth_Mod (Data, "linear_recurrence_nth_mod");
   begin
      --  Given each fixture row, when it is replayed, then the value or the error matches.
      Assert (G.Rows = 17 and then G.Error_Rows = 3, "guess rows");
      Assert (N.Rows = 19 and then N.Error_Rows = 5, "nth rows");
      Assert (M.Rows = 13 and then M.Error_Rows = 4, "nth_mod rows");
   end Replay;

   function Is_Overflow (R : Guess_Result) return Boolean
   is (not R.Ok and then R.Failure.Kind = Overflow);

   procedure Unit_Ports (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Max      : constant I128 := I128'Last;
      Inverse  : constant U64 := Pow_Mod (P1 mod P2, P2 - 2, P2);
      Half     : constant I128 := I128 (P1) * I128 (P2) / 2;
      Samples  : constant I128_Array := [0, 1, -1, Half, -Half];
      Total    : I128;
      Dead     : I128 := 0;
      Empty    : constant I128_Array (1 .. 0) := [];
      Newest   : constant I128 := 2**126 + 1;
      Work     : U64_Array (1 .. 8) := [others => 0];
      One      : U64_Array (1 .. 4) := [others => 0];
   begin
      --  Port of crt_symmetric_boundaries.
      for V of Samples loop
         Assert (Lift (U64 (V mod I128 (P1)), U64 (V mod I128 (P2)), Inverse) = V, "crt lift");
      end loop;
      --  Port of exact_check_overflow_and_early_mismatch.
      Assert (Is_Overflow (Verify ([Max, 0], [2])), "product overflow");
      Assert (Is_Overflow (Verify ([Max, 1, Max, 0], [1, 1, -1])), "sum overflow");
      Assert (Verify ([1, 0, Max], [2]) = (Ok => True, Found => False, Length => 0),
              "early mismatch");
      Assert (Verify (Empty, Empty).Found, "empty");
      --  Port of checked_step_sums_in_ascending_j_and_stops.
      Assert (Checked_Step ([1, 1], [0, 1], 0, Total) and then Total = 1, "step 1");
      Assert (Checked_Step ([1, 1], [3, 5], 1, Total) and then Total = 8, "step 2");
      Assert (not Checked_Step ([Max, 1, -1], [1, 1, 1], 0, Dead) and then Dead >= 0,
              "first partial sum");
      Assert (not Checked_Step ([2, -1], [2**126, Newest], 0, Dead) and then Dead >= 0,
              "wide product");
      --  Port of add_mod_reduces_a_sum_past_the_modulus.
      Assert (Add_Mod (5, 6, 7) = 4, "add_mod 7");
      Assert (Add_Mod (U64'Last - 1, U64'Last - 1, U64'Last) = U64'Last - 2, "add_mod high");
      Assert (Add_Mod (U64'Last - 1, 1, U64'Last) = 0, "add_mod wrap");
      --  Port of mul_reduce_reduces_from_the_high_degree.
      Work (3) := 0;
      Work (4) := 1;
      Mul_Reduce (Work, [1, 1], 1000, 2, 2, 2);
      Assert (Work (3) = 1 and then Work (4) = 1, "mul_reduce 1");
      Mul_Reduce (Work, [1, 1], 1000, 2, 2, 2);
      Assert (Work (3) = 2 and then Work (4) = 3, "mul_reduce 2");
      Mul_Reduce (Work, [1, 1], 2, 2, 2, 2);
      Assert (Work (3) = 1 and then Work (4) = 1, "mul_reduce 3");
      One (2) := 5;
      Mul_Reduce (One, [5], 7, 1, 1, 1);
      Assert (One (2) = 4, "mul_reduce order 1");
   end Unit_Ports;

end Recurrence_Tests;
