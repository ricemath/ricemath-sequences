--  Motzkin, Schroeder, zigzag, Bernoulli and Genocchi numbers. Every result is exact.

with Ricemath_Sequences.Combinatorial;
with Ricemath_Sequences.Euler_Transform;
with Ricemath_Sequences.Integers; use Ricemath_Sequences.Integers;

package Ricemath_Sequences.Named_Numbers
  with SPARK_Mode => Off  --  Checked 128-bit loops; not proved in this row.
is

   subtype U32 is Ricemath_Sequences.Combinatorial.U32;
   subtype I128 is Ricemath_Sequences.Euler_Transform.I128;

   type U128_Array is array (Positive range <>) of U128;
   --  Work memory of the caller, in entries (not bytes).

   subtype Count_Result is Ricemath_Sequences.Combinatorial.Count_Result;
   --  The output type is u128, the widest type of the Rust Uint trait.

   type Fraction_Result (Ok : Boolean := False) is record
      case Ok is
         when True =>
            Numerator   : I128 := 0;
            Denominator : U128 := 1;

         when False =>
            Failure : Error;
      end case;
   end record;
   --  A reduced fraction. The denominator is positive.

   type Signed_Result (Ok : Boolean := False) is record
      case Ok is
         when True =>
            Value : I128 := 0;

         when False =>
            Failure : Error;
      end case;
   end record;

   function Motzkin (N : U32) return Count_Result;
   --  Formula: sum over k of C(N, 2k) Catalan (k): 1, 1, 2, 4, 9, 21. Dimensionless.
   --  Errors: Overflow when the number does not fit u128.

   function Schroeder_Large (N : U32) return Count_Result;
   --  Formula: sum over k of C(N + k, 2k) Catalan (k): 1, 2, 6, 22, 90. Dimensionless.
   --  Errors: Overflow when the number does not fit u128.

   function Schroeder_Small (N : U32) return Count_Result;
   --  Half of Schroeder_Large for N >= 1, and 1 for N = 0. Dimensionless.
   --  Errors: Overflow when the number does not fit u128.

   function Zigzag_Work_Len (N : U32) return U64;
   --  Entries (not bytes) of work that Zigzag, Bernoulli and Genocchi need: 2 (N + 1).

   function Zigzag (N : U32; Work : in out U128_Array) return Count_Result;
   --  Euler zigzag number: 1, 1, 1, 2, 5, 16, 61. Work is overwritten. Dimensionless.
   --  Errors: Invalid_Input "work" for a short Work; Overflow when the result does not fit.

   function Bernoulli
     (N : U32; Work : in out U128_Array) return Fraction_Result;
   --  Bernoulli number B (N) as a reduced fraction, B (1) = -1/2. Dimensionless.
   --  Errors: Invalid_Input "work" for a short Work; Overflow for N >= 64 or when an
   --  intermediate does not fit u128.

   function Genocchi (N : U32; Work : in out U128_Array) return Signed_Result;
   --  Genocchi number 2 (1 - 2**N) B (N): 0, 1, -1, 0, 1, 0, -3. Dimensionless.
   --  Errors: Invalid_Input "work" for a short Work; Overflow when an intermediate
   --  or the result does not fit.

end Ricemath_Sequences.Named_Numbers;
