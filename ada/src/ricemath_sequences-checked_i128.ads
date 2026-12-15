--  Signed 128-bit integers with checked steps; a step that does not fit gives Ok = False.

with Ricemath_Sequences.Euler_Transform;

package Ricemath_Sequences.Checked_I128
  with
    SPARK_Mode =>
      Off  --  128-bit magnitude arithmetic; not proved in this row.
is

   subtype I128 is Ricemath_Sequences.Euler_Transform.I128;
   subtype I128_Array is Ricemath_Sequences.Euler_Transform.I128_Array;
   --  The types of the Euler transform row are shared.

   function Mul (A, B : I128; Product : out I128) return Boolean;
   --  Formula: Product = A * B. Returns False when it does not fit i128.

   function Add (A, B : I128; Sum : out I128) return Boolean;
   --  Formula: Sum = A + B. Returns False when it does not fit i128.

end Ricemath_Sequences.Checked_I128;
