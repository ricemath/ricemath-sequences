--  The n-th term of a linear recurrence with constant coefficients, exact and modulo a prime.

with Ricemath_Sequences.Checked_I128; use Ricemath_Sequences.Checked_I128;
with Ricemath_Sequences.Integers;     use Ricemath_Sequences.Integers;

package Ricemath_Sequences.Linear_Recurrence
  with SPARK_Mode => Off  --  Checked 128-bit loops; not proved in this row.
is

   type Term_Result (Ok : Boolean := False) is record
      case Ok is
         when True =>
            Value : I128 := 0;

         when False =>
            Failure : Error;
      end case;
   end record;

   type Mod_Result (Ok : Boolean := False) is record
      case Ok is
         when True =>
            Value : U64 := 0;

         when False =>
            Failure : Error;
      end case;
   end record;

   function Add_Mod (A, B, P : U64) return U64;
   --  (A + B) mod P through a u128 sum. P must be positive.

   function Checked_Step
     (Coeffs : I128_Array;
      Window : I128_Array;
      Start  : Natural;
      Total  : out I128) return Boolean;
   --  One ring-buffer step: the sum of c(j) * Window ((Start + k - j) mod k), ascending
   --  j, checked in i128. False when a product or a partial sum does not fit.

   procedure Mul_Reduce
     (Work              : in out U64_Array;
      Coeffs            : U64_Array;
      P                 : U64;
      Left, Right, Dest : Natural);
   --  Work (Left ..) * Work (Right ..) mod the characteristic polynomial, to Dest.
   --  Offsets count from Work'First; the product area starts at 2 k.

   function Linear_Recurrence_Nth
     (Coeffs : I128_Array;
      Init   : I128_Array;
      N      : U64;
      Work   : in out I128_Array) return Term_Result;
   --  Formula: a(n) = sum c(j) a(n-j), j = 1 .. k, from a(0 .. k-1) = Init; a ring buffer.
   --  Units: dimensionless integers. Each product and partial sum is checked in i128.
   --  Errors, in this order: Invalid_Input "coeffs" (empty); "init" (length differs);
   --  "work" (Work shorter than k); Overflow at the first step that does not fit.

   function Linear_Recurrence_Nth_Mod
     (Coeffs : U64_Array;
      Init   : U64_Array;
      N      : U64;
      P      : U64;
      Work   : in out U64_Array) return Mod_Result;
   --  Formula: a(n) mod P by x**n mod (x**k - sum c(j) x**(k-j)), square and multiply.
   --  Units: dimensionless residues in 0 .. P - 1.
   --  Errors, in this order: Invalid_Input "p" (P < 2); "coeffs" (empty or an element
   --  at least P); "init" (length differs or an element at least P); "work" (Work
   --  shorter than 4 k).

end Ricemath_Sequences.Linear_Recurrence;
