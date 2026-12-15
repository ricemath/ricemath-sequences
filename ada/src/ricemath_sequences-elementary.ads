--  Elementary counting numbers: factorials, derangements, polygonal and
--  pyramidal numbers. The output type is u128; a u64 caller checks the limit.

with Ricemath_Sequences.Integers;      use Ricemath_Sequences.Integers;
with Ricemath_Sequences.Combinatorial; use Ricemath_Sequences.Combinatorial;

package Ricemath_Sequences.Elementary
  with SPARK_Mode => Off  --  Checked 128-bit loops; not proved.
is

   type Index_Result (Ok : Boolean := False) is record
      case Ok is
         when True =>
            Found : Boolean := False;
            Index : U64 := 0;

         when False =>
            Failure : Error;
      end case;
   end record;

   function Factorial (N : U32) return Count_Result;
   --  Formula: N! = 1 * 2 * ... * N, 0! = 1. Dimensionless count.
   --  Errors: Overflow when the result does not fit u128 (N > 34).

   function Double_Factorial (N : U32) return Count_Result;
   --  Formula: N * (N - 2) * ..., 0!! = 1. Dimensionless count.
   --  Errors: Overflow when the result does not fit u128.

   function Subfactorial (N : U32) return Count_Result;
   --  Formula: !N = N * !(N - 1) + (-1)**N, !0 = 1. Dimensionless count.
   --  Errors: Overflow when the result does not fit u128.

   function Polygonal (S : U32; N : U64) return Count_Result;
   --  Formula: P(S, N) = N + (S - 2) * N * (N - 1) / 2. Dimensionless.
   --  Errors, in order: Invalid_Input "s" for S < 3; Overflow.

   function Pyramidal (S : U32; N : U64) return Count_Result;
   --  Formula: sum of P(S, I) for I = 0 .. N. Dimensionless.
   --  Errors, in order: Invalid_Input "s" for S < 3; Overflow.

   function Polygonal_Index (S : U32; X : U64) return Index_Result;
   --  Formula: N with P(S, N) = X; Found is False for a nonmember.
   --  Errors: Invalid_Input "s" for S < 3, also when X = 0.

   function Pairs (N : U128; Ok : out Boolean) return U128;
   --  C(N, 2) with the halving before the product; Ok is False on overflow.

   function Triples (N : U128; Ok : out Boolean) return U128;
   --  C(N + 1, 3) with the reduction before the products.

end Ricemath_Sequences.Elementary;
