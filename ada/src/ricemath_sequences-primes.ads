--  Primality, the next and the previous prime, the first primes and the n-th prime.

with Ricemath_Sequences.Combinatorial;
with Ricemath_Sequences.Integers; use Ricemath_Sequences.Integers;

package Ricemath_Sequences.Primes
  with
    SPARK_Mode =>
      Off  --  Calls the unproved walk helpers; not proved in this row.
is

   subtype U32 is Ricemath_Sequences.Combinatorial.U32;

   type Prime_Result (Ok : Boolean := False) is record
      case Ok is
         when True =>
            Value : U64 := 2;

         when False =>
            Failure : Error;
      end case;
   end record;

   function Is_Prime (N : U64) return Boolean;
   --  Formula: true when N has exactly two divisors. Dimensionless; no errors.

   function Next_Prime (N : U64) return Prime_Result;
   --  Formula: the smallest prime above N. Dimensionless.
   --  Errors: Overflow when none fits u64 (N >= 18446744073709551557).

   function Prev_Prime (N : U64) return Prime_Result;
   --  Formula: the largest prime below N. Dimensionless.
   --  Errors: No_Value for N <= 2.

   procedure Primes_Into (Output : in out U64_Array);
   --  Formula: Output (i) is the i-th prime, from 2. Dimensionless; no errors.

   function Nth_Prime (N : U32) return Prime_Result;
   --  Formula: the one-based N-th prime, Nth_Prime (1) = 2. Dimensionless.
   --  Errors: Invalid_Input "n" for N = 0; Overflow if the walk exhausts u64.

end Ricemath_Sequences.Primes;
