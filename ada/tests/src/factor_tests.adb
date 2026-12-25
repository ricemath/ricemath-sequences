with AUnit.Assertions; use AUnit.Assertions;
with Ricemath_Sequences; use Ricemath_Sequences;
with Ricemath_Sequences.Integers; use Ricemath_Sequences.Integers;
with Ricemath_Sequences.Factorization; use Ricemath_Sequences.Factorization;
--  The integer results are exact; the abc quality uses the tolerance of the Rust test.
package body Factor_Tests is

   procedure Unit_Checks (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Two_127_Minus_1 : constant U128 := 2**127 - 1;
      P64             : constant U128 := 18_446_744_073_709_551_557;
      Q32             : constant U128 := 4_294_967_311;
      Pairs64         : Prime_Power_64_Array (1 .. 15);
      Pairs128        : Prime_Power_128_Array (1 .. 26);
      Short           : Prime_Power_64_Array (1 .. 2);
      Short128        : Prime_Power_128_Array (1 .. 2);
   begin
      --  Given 2**127 - 1, 0, 1, 2, u128 maximum, when tested, then the answers are known.
      Assert (Is_Prime_U128 (Two_127_Minus_1) = Probable_Prime, "2^127 - 1");
      Assert (Is_Prime_U128 (0) = Composite and then Is_Prime_U128 (1) = Composite
              and then Is_Prime_U128 (2) = Prime and then Is_Prime_U128 (97) = Prime
              and then Is_Prime_U128 (U128'Last) = Composite, "small values");
      --  Given a square and a product of two primes above 2**32, then Composite.
      Assert (Is_Prime_U128 (Q32 * Q32) = Composite, "square");
      Assert (Is_Prime_U128 (P64 * Q32) = Composite, "product");
      Assert (Is_Prime_U128 (P64) = Prime, "largest prime below 2^64");

      --  Given the u64 maximum, then the seven known primes come back.
      declare
         R    : constant Factor_Result := Factor (U64'Last, Pairs64);
         Want : constant array (1 .. 7) of U64 :=
           [3, 5, 17, 257, 641, 65_537, 6_700_417];
      begin
         Assert (R.Ok and then R.Count = 7, "u64 max count");
         for I in Want'Range loop
            Assert (Pairs64 (I).Prime = Want (I) and then Pairs64 (I).Exponent = 1,
                    "u64 max pair");
         end loop;
      end;
      declare
         R : constant Factor_Result := Factor (360, Pairs64);
      begin
         Assert (R.Ok and then R.Count = 3
                 and then Pairs64 (1) = (2, 3) and then Pairs64 (2) = (3, 2)
                 and then Pairs64 (3) = (5, 1), "360");
      end;
      Assert (Factor (1, Pairs64).Ok and then Factor (1, Pairs64).Count = 0, "factor 1");
      --  Given n = 0 or a short output, then Invalid_Input comes back.
      Assert (not Factor (0, Pairs64).Ok
              and then Factor (0, Pairs64).Failure.Kind = Invalid_Input
              and then Factor (0, Pairs64).Failure.Name (1 .. 1) = "n", "factor 0");
      Assert (not Factor (30, Short).Ok
              and then Factor (30, Short).Failure.Name (1 .. 3) = "out", "short out");

      --  Given 6 * p * q with p, q above 2**32, then it splits completely.
      declare
         R : constant Factor_128_Result := Factor_U128 (P64 * Q32 * 6, 1_000_000, Pairs128);
      begin
         Assert (R.Ok and then R.Count = 4 and then R.Rest = 1, "u128 complete");
         Assert (Pairs128 (1).Prime = 2 and then Pairs128 (2).Prime = 3
                 and then Pairs128 (3).Prime = Q32 and then Pairs128 (4).Prime = P64,
                 "u128 order");
      end;
      declare
         R : constant Factor_128_Result := Factor_U128 (2**100, 1000, Pairs128);
      begin
         Assert (R.Ok and then R.Count = 1 and then R.Rest = 1
                 and then Pairs128 (1).Prime = 2 and then Pairs128 (1).Exponent = 100,
                 "2^100");
      end;
      --  Given a step limit of 0, then a product of two large primes stays in Rest.
      declare
         M : constant U128 := Q32 * 4_294_967_357;
         R : constant Factor_128_Result := Factor_U128 (M * 3, 0, Pairs128);
      begin
         Assert (R.Ok and then R.Count = 1 and then R.Rest = M, "step limit");
      end;
      Assert (not Factor_U128 (0, 10, Pairs128).Ok, "u128 zero");
      Assert (not Factor_U128 (30, 10, Short128).Ok
              and then Factor_U128 (30, 10, Short128).Failure.Name (1 .. 3) = "out",
              "u128 short out");

      --  Given radical inputs, then the known values come back.
      Assert (Radical (1).Value = 1 and then Radical (360).Value = 30
              and then Radical (U64'Last).Value = U64'Last
              and then Radical (2**63).Value = 2, "radical");
      Assert (not Radical (0).Ok and then Radical (0).Failure.Kind = Invalid_Input,
              "radical 0");

      --  Given the triple 2 + 3**10 * 109 = 23**5, then the quality is known.
      declare
         Q : constant Long_Float_Results.Result := Abc_Quality (2, 59_049 * 109, 6_436_343);
      begin
         Assert (Q.Ok and then abs (Q.Value - 1.629_911_684_13) < 1.0e-10, "abc value");
      end;
      Assert (abs (Abc_Quality (1, 1, 2).Value - 1.0) < 1.0e-15, "abc 1 1 2");
      Assert (not Abc_Quality (0, 1, 1).Ok and then not Abc_Quality (1, 0, 1).Ok
              and then not Abc_Quality (2, 4, 6).Ok and then not Abc_Quality (1, 2, 4).Ok,
              "abc invalid");
      Assert (Abc_Quality (U64'Last, 2, 1).Failure.Kind = Overflow, "abc overflow");
   end Unit_Checks;

end Factor_Tests;
