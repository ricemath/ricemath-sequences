--  Exact integer magnitudes in scalar, list and pair output text.

package Ricemath_Sequences.Integer_Text
  with SPARK_Mode => On
is
   U128_Max : constant String := "340282366920938463463374607431768211455";
   function Above_Limit (Output, Limit : String) return Boolean
   with Pre => Output'Last < Integer'Last;
   --  Ignore noninteger tokens. Check each magnitude against Limit and u128.
end Ricemath_Sequences.Integer_Text;
