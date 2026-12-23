with AUnit.Assertions; use AUnit.Assertions;
with Ricemath_Sequences.Integers; use Ricemath_Sequences.Integers;
with Ricemath_Sequences.Primes;
package body Integer_Tests is
   procedure Helpers (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      function Trial_Prime (N : U64) return Boolean is
         D : U64 := 2;
      begin
         if N < 2 then return False; end if;
         while D <= N / D loop
            if N mod D = 0 then return False; end if;
            D := D + 1;
         end loop;
         return True;
      end Trial_Prime;
      function Reference_Mul (A, B, M : U64) return U64 is
         X : U128 := U128 (A) mod U128 (M);
         K : U64 := B;
         R : U128 := 0;
      begin
         while K > 0 loop
            if K mod 2 = 1 then R := (R + X) mod U128 (M); end if;
            X := (X + X) mod U128 (M);
            K := K / 2;
         end loop;
         return U64 (R);
      end Reference_Mul;
      Edges : constant array (Positive range <>) of U64 :=
        [0, 1, 2, 3, 37, 47, 49, 2 ** 32, U64'Last - 1, U64'Last];
      R : U64;
   begin
      --  Given small integers, when primality is tested, then trial division agrees.
      for N in U64 range 0 .. 3000 loop
         Assert (Is_Prime (N) = Trial_Prime (N), "small primality" & N'Image);
      end loop;
      --  Given large inputs, when Miller-Rabin runs, then pseudoprimes are rejected.
      for N of U64_Array'[3_215_031_751, 3_825_123_056_546_413_051,
                          (2 ** 32 - 5) ** 2, U64'Last] loop
         Assert (not Is_Prime (N), "composite" & N'Image);
      end loop;
      Assert (Is_Prime (U64'Last - 58), "largest u64 prime");
      Assert (Is_Prime (2 ** 61 - 1), "Mersenne prime");
      --  Given boundary operands, when modular products run, then double-add agrees.
      for A of Edges loop
         for B of Edges loop
            for M of Edges loop
               if M > 0 then
                  Assert (Mul_Mod (A, B, M) = Reference_Mul (A, B, M), "mul mod");
               end if;
            end loop;
         end loop;
      end loop;
      --  Given exponents including zero, when powering runs, then repeated products agree.
      for M in U64 range 1 .. 30 loop
         for B in U64 range 0 .. 30 loop
            R := 1 mod M;
            for E in U64 range 0 .. 20 loop
               Assert (Pow_Mod (B, E, M) = R, "pow mod");
               R := Reference_Mul (R, B, M);
            end loop;
         end loop;
      end loop;
      --  Given small pairs, when gcd runs, then it is the greatest common divisor.
      for A in U64 range 0 .. 79 loop
         for B in U64 range 0 .. 79 loop
            R := Gcd (A, B);
            if R = 0 then
               Assert (A = 0 and B = 0, "zero gcd");
            else
               Assert (A mod R = 0 and B mod R = 0, "divisibility");
               for D in U64 range R + 1 .. U64'Max (A, B) loop
                  Assert (A mod D /= 0 or B mod D /= 0, "greatest divisor");
               end loop;
            end if;
         end loop;
      end loop;
      --  Given integer roots, when square roots run, then the floor bounds hold.
      for N in U64 range 0 .. 3000 loop
         R := Isqrt (N);
         Assert (R * R <= N and (R + 1) * (R + 1) > N, "sqrt floor");
      end loop;
      for N of Edges loop
         R := Isqrt (N);
         Assert (U128 (R) * U128 (R) <= U128 (N) and then
           U128 (R + 1) * U128 (R + 1) > U128 (N), "sqrt boundary");
      end loop;
      Assert (Gcd (U64'Last, 0) = U64'Last, "gcd boundary");
      Assert (Gcd (U64'Last, U64'Last - 1) = 1, "coprime boundary");
      --  Given the sieve, when 20,000 primes are listed, then each is the next trial prime.
      declare
         Listed : U64_Array (1 .. 20_000);
         Cand   : U64 := 1;
      begin
         Ricemath_Sequences.Primes.Primes_Into (Listed);
         for Item of Listed loop
            Cand := Cand + 1;
            while not Trial_Prime (Cand) loop
               Cand := Cand + 1;
            end loop;
            Assert (Item = Cand, "sieve prime" & Cand'Image);
         end loop;
      end;
   end Helpers;
end Integer_Tests;
