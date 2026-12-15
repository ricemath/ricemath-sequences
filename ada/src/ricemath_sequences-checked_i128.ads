--  Signed 128-bit integers with checked steps; a step that does not fit gives Ok = False.

package Ricemath_Sequences.Checked_I128
  with SPARK_Mode => Off  --  128-bit magnitude arithmetic; not proved in this row.
is

   type I128 is range -2**127 .. 2**127 - 1;
   type I128_Array is array (Positive range <>) of I128;

   function Mul (A, B : I128; Product : out I128) return Boolean;
   --  Formula: Product = A * B. Returns False when it does not fit i128.

   function Add (A, B : I128; Sum : out I128) return Boolean;
   --  Formula: Sum = A + B. Returns False when it does not fit i128.

end Ricemath_Sequences.Checked_I128;
