--  The binomial transform and its inverse, and the Moebius transform and its
--  inverse, of i128 sequences. Every term and partial sum is a checked i128
--  step; the first step that does not fit is Overflow.

with Ricemath_Sequences.Euler_Transform;
with Ricemath_Sequences.Integers; use Ricemath_Sequences.Integers;

package Ricemath_Sequences.Transform
  with
    SPARK_Mode => Off  --  Checked 128-bit arithmetic; not proved in this row.
is

   subtype I128 is Ricemath_Sequences.Euler_Transform.I128;
   subtype I128_Array is Ricemath_Sequences.Euler_Transform.I128_Array;
   subtype Status is Ricemath_Sequences.Euler_Transform.Status;
   --  The types of the Euler transform row are shared.

   function Binomial_Transform
     (A : I128_Array; Output : in out I128_Array) return Status
   with Pre => A'First = 1 and then Output'First = 1;
   --  Formula: b_n = sum over k = 0 .. n of C (n, k) * a_k; A (1) = a_0.
   --  Dimensionless. Errors, in order: Invalid_Input "a" (more than 128
   --  terms); Invalid_Input "out" (buffer too short); Overflow at the first
   --  checked i128 step that does not fit.

   function Inverse_Binomial_Transform
     (A : I128_Array; Output : in out I128_Array) return Status
   with Pre => A'First = 1 and then Output'First = 1;
   --  Formula: b_n = sum over k = 0 .. n of (-1)**(n - k) * C (n, k) * a_k.
   --  Dimensionless. Errors: the same as Binomial_Transform.

   function Mobius_Transform
     (A : I128_Array; Output : in out I128_Array) return Status
   with Pre => A'First = 1 and then Output'First = 1;
   --  Formula: b_n = sum over d | n of mu (n / d) * a_d; A (1) = a_1.
   --  Dimensionless. Errors, in order: Invalid_Input "out" (buffer too
   --  short); Overflow at the first checked i128 step that does not fit.

   function Inverse_Mobius_Transform
     (A : I128_Array; Output : in out I128_Array) return Status
   with Pre => A'First = 1 and then Output'First = 1;
   --  Formula: b_n = sum over d | n of a_d; A (1) = a_1. Dimensionless.
   --  Errors: the same as Mobius_Transform.

   function Mobius_Mu (M : U128) return Integer
   with Pre => M >= 1;
   --  The Moebius function by trial division up to the square root of M.
   --  Dimensionless; no errors.

end Ricemath_Sequences.Transform;
