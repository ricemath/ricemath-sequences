--  Arithmetic functions of the prime factorization: totient, divisor count,
--  divisor sums and the two prime omega counts. The result type is the u128
--  Count_Result of the combinatorial package, the widest type of the Rust Uint trait.

with Ricemath_Sequences.Integers;      use Ricemath_Sequences.Integers;
with Ricemath_Sequences.Combinatorial; use Ricemath_Sequences.Combinatorial;

package Ricemath_Sequences.Arithmetic
  with
    SPARK_Mode =>
      Off  --  Pollard rho walk with checked 128-bit sums; not proved.
is

   type Mobius_Result (Ok : Boolean := False) is record
      case Ok is
         when True =>
            Value : Integer range -1 .. 1 := 0;

         when False =>
            Failure : Error;
      end case;
   end record;
   --  The Rust result is i8; the value is -1, 0 or 1.

   function Mobius (N : U64) return Mobius_Result;
   --  Formula: 0 when a square divides N, else (-1)**k for k distinct primes.
   --  Dimensionless. Errors: Invalid_Input "n" for N = 0.

   function Totient (N : U64) return Count_Result;
   --  Formula: the count of 1 .. N coprime to N, the product of p**(e-1) * (p-1).
   --  Dimensionless count. Errors: Invalid_Input "n" for N = 0.

   function Divisor_Count (N : U64) return Count_Result;
   --  Formula: the product of (e + 1) over the prime powers of N. Dimensionless.
   --  Errors: Invalid_Input "n" for N = 0.

   function Divisor_Sigma (K : U32; N : U64) return Count_Result;
   --  Formula: the sum of d**K over the divisors d of N; K = 0 counts divisors.
   --  Dimensionless. Errors, in order: Invalid_Input "n" for N = 0;
   --  Overflow when the exact sum does not fit u128.

   function Omega (N : U64) return Count_Result;
   --  Formula: the number of distinct primes dividing N, omega (1) = 0.
   --  Dimensionless count. Errors: Invalid_Input "n" for N = 0.

   function Big_Omega (N : U64) return Count_Result;
   --  Formula: the number of prime factors of N with multiplicity. Dimensionless.
   --  Errors: Invalid_Input "n" for N = 0.

end Ricemath_Sequences.Arithmetic;
