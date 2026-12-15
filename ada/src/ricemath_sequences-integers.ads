--  Exact integer helpers for the arithmetic functions. No allocation is used.

package Ricemath_Sequences.Integers
  with SPARK_Mode => On
is
   type U64 is mod 2**64;
   type U128 is mod 2**128;
   type U64_Array is array (Positive range <>) of U64;

   function Gcd (A, B : U64) return U64;
   --  Greatest common divisor, with gcd (0, 0) = 0. Dimensionless; no errors.

   function Isqrt (N : U64) return U64
   with Post => Isqrt'Result < 2**32;
   --  Floor of sqrt (N). Dimensionless integer; no errors.

   function Mul_Mod (A, B, M : U64) return U64
   with Pre => M > 0, Post => Mul_Mod'Result < M;
   --  A * B mod M through a u128 product. Dimensionless; M must be positive.

   function Pow_Mod (B, E, M : U64) return U64
   with Pre => M > 0, Post => Pow_Mod'Result < M;
   --  B ** E mod M, including 0 ** 0 = 1 mod M. Same units and domain.

   function Is_Prime (N : U64) return Boolean;
   --  Trial division then Miller-Rabin at the 12 prime bases 2 through 37.
   --  Deterministic for u64 inputs. Dimensionless; no errors.
end Ricemath_Sequences.Integers;
