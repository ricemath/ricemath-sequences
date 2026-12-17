--  The Euler transform of an i128 sequence and its inverse. Indexes run from
--  1: A (1) = a_1 and Output (1) = b_1. The transform maps
--  1 + sum b_n x**n = product of (1 - x**k)**(-a_k).

package Ricemath_Sequences.Euler_Transform
  with SPARK_Mode => Off  --  Checked 128-bit arithmetic by exceptions.
is

   type I128 is range -(2**127) .. 2**127 - 1;
   type I128_Array is array (Positive range <>) of I128;

   type Status (Ok : Boolean := True) is record
      case Ok is
         when True =>
            null;

         when False =>
            Failure : Error;
      end case;
   end record;

   function Euler_Transform
     (A : I128_Array; Output, Work : in out I128_Array) return Status
   with Pre => A'First = 1 and then Output'First = 1 and then Work'First = 1;
   --  Formula: c_k = sum of d * a_d over d | k;
   --  b_n = (c_n + sum of c_k * b_(n-k), k = 1 .. n - 1) / n. Dimensionless.
   --  Errors, in order: Invalid_Input "out" and "work" (buffer too short);
   --  Overflow at the first checked i128 step that does not fit.

   function Inverse_Euler_Transform
     (B : I128_Array; Output, Work : in out I128_Array) return Status
   with Pre => B'First = 1 and then Output'First = 1 and then Work'First = 1;
   --  Formula: c_n = n * b_n - sum of c_k * b_(n-k), k = 1 .. n - 1;
   --  a_n = (sum of mu (n / d) * c_d over d | n) / n. Dimensionless.
   --  Errors: the same as Euler_Transform.

   function Mu (N : Positive) return Integer;
   --  The Moebius function by trial division. Dimensionless; no errors.

end Ricemath_Sequences.Euler_Transform;
