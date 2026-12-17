--  The Berlekamp-Massey algorithm over GF (p): the shortest linear recurrence.

with Ricemath_Sequences.Integers; use Ricemath_Sequences.Integers;

package Ricemath_Sequences.Berlekamp_Massey
  with
    SPARK_Mode =>
      Off  --  Loops over modular arithmetic; not proved in this row.
is

   type Length_Result (Ok : Boolean := False) is record
      case Ok is
         when True =>
            Length : Natural := 0;

         when False =>
            Failure : Error;
      end case;
   end record;

   function Sub_Mod (A, B, P : U64) return U64
   with Pre => A < P and then B < P;
   --  A - B mod P for residues; it cannot overflow, even for large P.

   function Berlekamp_Massey
     (Seq   : U64_Array;
      P     : U64;
      Out_C : in out U64_Array;
      Work  : in out U64_Array) return Length_Result;
   --  Formula: the shortest L with a(i) = sum c(j) a(i-j) mod P, i = L .. Seq'Length - 1.
   --  Units: dimensionless residues. Out_C (1 .. L) receives c(1) .. c(L).
   --  Errors, in this order: Invalid_Input "p" (P not prime); "seq" (an element is
   --  at least P); "out" (Out_C shorter than Seq); "work" (Work shorter than
   --  2 * Seq'Length + 2). After an error Out_C and Work are unspecified.

end Ricemath_Sequences.Berlekamp_Massey;
