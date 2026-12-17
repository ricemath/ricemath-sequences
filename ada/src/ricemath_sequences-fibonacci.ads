--  The Fibonacci numbers F(n) and the Lucas numbers L(n), exact in u128.

with Ricemath_Sequences.Integers;      use Ricemath_Sequences.Integers;
with Ricemath_Sequences.Combinatorial; use Ricemath_Sequences.Combinatorial;

package Ricemath_Sequences.Fibonacci
  with SPARK_Mode => Off  --  Checked 128-bit loops; not proved.
is

   type U128_Array is array (Positive range <>) of U128;

   type Fill_Result (Ok : Boolean := True) is record
      case Ok is
         when True =>
            null;

         when False =>
            Failure : Error;
      end case;
   end record;

   type Index_Result (Found : Boolean := False) is record
      case Found is
         when True =>
            Index : U32 := 0;

         when False =>
            null;
      end case;
   end record;

   function Fibonacci (N : U32) return Count_Result;
   --  Formula: F(0) = 0, F(1) = 1, F(n) = F(n - 1) + F(n - 2). Dimensionless.
   --  Errors: Overflow when F(N) does not fit u128 (N > 186).

   function Lucas (N : U32) return Count_Result;
   --  Formula: L(0) = 2, L(1) = 1, the same recurrence. Dimensionless.
   --  Errors: Overflow when L(N) does not fit u128.

   function Fibonacci_Into (Output : in out U128_Array) return Fill_Result;
   --  Fills Output with F(0), F(1), ... Dimensionless.
   --  Errors: Overflow when a term does not fit u128; Output is then
   --  unspecified.

   function Fibonacci_Index (X : U128) return Index_Result;
   --  The index N with F(N) = X (N = 1 for X = 1); Found is False if none.

   function Term (A0, A1 : U128; N : U32; Ok : out Boolean) return U128;
   --  Term N of the Fibonacci rule from A0, A1; stops at the first overflow.

end Ricemath_Sequences.Fibonacci;
