--  Exact counting numbers: binomial, Catalan, Bell and Stirling numbers.

with Ricemath_Sequences.Integers; use Ricemath_Sequences.Integers;

package Ricemath_Sequences.Combinatorial
  with SPARK_Mode => Off  --  Checked 128-bit loops; not proved in this row.
is

   type U32 is mod 2**32;

   type Count_Result (Ok : Boolean := False) is record
      case Ok is
         when True =>
            Value : U128 := 0;

         when False =>
            Failure : Error;
      end case;
   end record;
   --  The output type is u128, the widest type of the Rust Uint trait.

   function Binomial (N, K : U64) return Count_Result;
   --  Formula: C(N, K) = N! / (K! (N - K)!), 0 when K > N. Dimensionless.
   --  Errors: Overflow when the number does not fit u128.

   function Catalan (N : U32) return Count_Result;
   --  Formula: C(2N, N) / (N + 1). Dimensionless.
   --  Errors: Overflow for N > 1000 or when the number does not fit u128.

   function Bell (N : U32) return Count_Result;
   --  Formula: the number of partitions of an N-set (Bell triangle). Dimensionless.
   --  Errors: Overflow for N >= 64 or when the number does not fit u128.

   function Stirling_Band (N, K : U32; First : Boolean) return Count_Result;
   --  Stirling numbers of the first kind (First) or the second kind. Dimensionless.
   --  Errors, in this order: Invalid_Input "n" for N > 65535; Overflow when
   --  N - K is at least 35 (first kind) or 128 (second kind), or on u128 overflow.

   function Stirling2 (N, K : U32) return Count_Result;
   --  S(N, K) of the second kind; the errors of Stirling_Band.

   function Stirling1 (N, K : U32) return Count_Result;
   --  Unsigned s(N, K) of the first kind; the errors of Stirling_Band.

end Ricemath_Sequences.Combinatorial;
