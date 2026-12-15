--  A guess of an integer linear recurrence from the first terms of a sequence.

with Ricemath_Sequences.Checked_I128; use Ricemath_Sequences.Checked_I128;
with Ricemath_Sequences.Integers;     use Ricemath_Sequences.Integers;

package Ricemath_Sequences.Guess
  with SPARK_Mode => Off  --  Checked 128-bit loops; not proved in this row.
is

   type Guess_Result (Ok : Boolean := False) is record
      case Ok is
         when True =>
            Found  : Boolean := False;
            Length : Natural := 0;

         when False =>
            Failure : Error;
      end case;
   end record;

   P1 : constant U64 := 2**61 - 1;
   P2 : constant U64 := 2**31 - 1;
   --  The two primes of the method.

   function Lift (R1, R2, Inverse : U64) return I128;
   --  Symmetric CRT lift of (R1 mod P1, R2 mod P2); Inverse is the inverse of P1 mod P2.

   function Verify (Seq : I128_Array; C : I128_Array) return Guess_Result;
   --  The exact check of every term from index C'Length on; Overflow at the first
   --  product or partial sum that does not fit i128.

   function Guess_Linear_Recurrence
     (Seq : I128_Array; Out_C : in out I128_Array; Work : in out U64_Array)
      return Guess_Result;
   --  Formula: the shortest L with a(i) = sum c(j) a(i-j), 2 L <= Seq'Length, found by
   --  Berlekamp-Massey mod 2**61 - 1 and mod 2**31 - 1, a symmetric CRT lift and an
   --  exact i128 check. Found = False when there is no such integer recurrence.
   --  Units: dimensionless integers. Out_C (1 .. L) receives c(1) .. c(L).
   --  Errors, in this order: Invalid_Input "out" (Out_C shorter than Seq); "work"
   --  (Work shorter than 5 * Seq'Length + 2); Overflow at the first product or partial
   --  sum of the check that does not fit i128. After an error the buffers are unspecified.

end Ricemath_Sequences.Guess;
