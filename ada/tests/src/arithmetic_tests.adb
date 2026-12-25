with Ada.Strings.Fixed;
with Ada.Strings.Unbounded; use Ada.Strings.Unbounded;
with AUnit.Assertions; use AUnit.Assertions;
with Fixtures; use Fixtures;
with Ricemath_Sequences; use Ricemath_Sequences;
with Ricemath_Sequences.Integers; use Ricemath_Sequences.Integers;
with Ricemath_Sequences.Combinatorial; use Ricemath_Sequences.Combinatorial;
with Ricemath_Sequences.Arithmetic; use Ricemath_Sequences.Arithmetic;
--  The rows are exact integers: there is no f32 or f64 bound to apply.
package body Arithmetic_Tests is

   function Img (V : U128) return String
   is (Ada.Strings.Fixed.Trim (V'Image, Ada.Strings.Both));

   function To_Outcome (R : Count_Result) return Outcome
   is (if R.Ok then (Ok => True, Value => To_Unbounded_String (Img (R.Value)))
       else (Ok => False, Failure => R.Failure));

   function N_Of (C : Fixture_Case) return U64
   is (U64'Value (Field (C, 2)));

   function Totient_Row (C : Fixture_Case) return Outcome
   is (To_Outcome (Totient (N_Of (C))));
   function Mobius_Row (C : Fixture_Case) return Outcome is
      R : constant Mobius_Result := Mobius (N_Of (C));
   begin
      return
        (if R.Ok then (Ok => True, Value => To_Unbounded_String (Ada.Strings.Fixed.Trim (R.Value'Image, Ada.Strings.Both)))
         else (Ok => False, Failure => R.Failure));
   end Mobius_Row;
   function Count_Row (C : Fixture_Case) return Outcome
   is (To_Outcome (Divisor_Count (N_Of (C))));
   function Omega_Row (C : Fixture_Case) return Outcome
   is (To_Outcome (Omega (N_Of (C))));
   function Big_Omega_Row (C : Fixture_Case) return Outcome
   is (To_Outcome (Big_Omega (N_Of (C))));

   function Sigma_Row (C : Fixture_Case) return Outcome is
      Args : constant String := Field (C, 2);
      Semi : constant Natural := Ada.Strings.Fixed.Index (Args, ";");
   begin
      return To_Outcome
        (Divisor_Sigma
           (U32'Value (Args (Args'First .. Semi - 1)),
            U64'Value (Args (Semi + 1 .. Args'Last))));
   end Sigma_Row;

   procedure Replay (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Data : constant Table := Read ("tests/fixtures/values.tsv");
      function Run_Totient is new Replay_Rows (Totient_Row);
      function Run_Mobius is new Replay_Rows (Mobius_Row);
      function Run_Count is new Replay_Rows (Count_Row);
      function Run_Sigma is new Replay_Rows (Sigma_Row);
      function Run_Omega is new Replay_Rows (Omega_Row);
      function Run_Big is new Replay_Rows (Big_Omega_Row);
   begin
      --  Given each fixture row, when it is replayed, then the value or the error matches.
      Assert (Run_Totient (Data, "totient").Rows > 0, "totient rows");
      Assert (Run_Totient (Data, "totient").Error_Rows = 1, "totient errors");
      Assert (Run_Mobius (Data, "mobius").Rows > 0, "mobius rows");
      Assert (Run_Mobius (Data, "mobius").Error_Rows = 1, "mobius errors");
      Assert (Run_Count (Data, "divisor_count").Rows > 0, "divisor_count rows");
      Assert (Run_Sigma (Data, "divisor_sigma").Error_Rows >= 2, "divisor_sigma errors");
      Assert (Run_Omega (Data, "omega").Rows > 0, "omega rows");
      Assert (Run_Big (Data, "big_omega").Rows > 0, "big_omega rows");
   end Replay;

   procedure Unit_Checks (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Bad : constant array (1 .. 5) of Count_Result :=
        [Totient (0), Divisor_Count (0), Divisor_Sigma (1, 0), Omega (0), Big_Omega (0)];
   begin
      --  Given N = 0, when each function runs, then Invalid_Input "n" comes back.
      for R of Bad loop
         Assert (not R.Ok and then R.Failure.Kind = Invalid_Input
                 and then R.Failure.Name (1 .. R.Failure.Name_Last) = "n", "n = 0");
      end loop;
      Assert (not Mobius (0).Ok and then Mobius (0).Failure.Kind = Invalid_Input, "mobius n = 0");
      Assert (Mobius (1).Value = 1 and then Mobius (6).Value = 1 and then Mobius (2).Value = -1
              and then Mobius (12).Value = 0, "mobius small");
      --  Given N = 1, then the empty factorization applies.
      Assert (Totient (1).Value = 1 and then Divisor_Count (1).Value = 1
              and then Divisor_Sigma (5, 1).Value = 1 and then Omega (1).Value = 0
              and then Big_Omega (1).Value = 0, "n = 1");
      --  Given 12 = 2**2 * 3, small values are known.
      Assert (Totient (12).Value = 4 and then Divisor_Count (12).Value = 6
              and then Divisor_Sigma (1, 12).Value = 28 and then Omega (12).Value = 2
              and then Big_Omega (12).Value = 3, "n = 12");
      --  Given a large semiprime (two 31-bit primes) and the u64 maximum, factoring ends.
      Assert (Omega (2_147_483_647 * 2_147_483_629).Value = 2, "large semiprime");
      Assert (Big_Omega (U64'Last).Value = 7, "u64 maximum");
      --  Given a power too large for u128, then Overflow comes back.
      Assert (not Divisor_Sigma (200, 2).Ok
              and then Divisor_Sigma (200, 2).Failure.Kind = Overflow, "sigma overflow");
   end Unit_Checks;

end Arithmetic_Tests;
