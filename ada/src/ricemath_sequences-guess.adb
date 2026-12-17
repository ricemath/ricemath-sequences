with Ricemath_Sequences.Berlekamp_Massey;
with Ricemath_Sequences.Euler_Transform;

package body Ricemath_Sequences.Guess
  with SPARK_Mode => Off
is

   use type Ricemath_Sequences.Euler_Transform.I128;
   function Berlekamp_Massey
     (Seq   : U64_Array;
      P     : U64;
      Out_C : in out U64_Array;
      Work  : in out U64_Array)
      return Ricemath_Sequences.Berlekamp_Massey.Length_Result
   renames Ricemath_Sequences.Berlekamp_Massey.Berlekamp_Massey;

   Reason : constant String :=
     "recurrence check product or partial sum does not fit i128";

   procedure Reduce (Seq : I128_Array; Prime : U64; Reduced : out U64_Array) is
   begin
      for I in 0 .. Seq'Length - 1 loop
         Reduced (Reduced'First + I) :=
           U64 (Seq (Seq'First + I) mod I128 (Prime));
      end loop;
   end Reduce;

   function Lift (R1, R2, Inverse : U64) return I128 is
      Residue    : constant U64 := R1 mod P2;
      Difference : constant U64 :=
        (if R2 >= Residue then R2 - Residue else P2 - (Residue - R2));
      Modulus    : constant I128 := I128 (P1) * I128 (P2);
      Value      : constant I128 :=
        I128 (R1) + I128 (P1) * I128 (Mul_Mod (Difference, Inverse, P2));
   begin
      return (if Value > Modulus / 2 then Value - Modulus else Value);
   end Lift;

   --  Exact check of every term from index L on; Overflow at the first step that fails.
   function Verify (Seq : I128_Array; C : I128_Array) return Guess_Result is
      Sum, Product : I128;
   begin
      for I in C'Length .. Seq'Length - 1 loop
         Sum := 0;
         for J in 1 .. C'Length loop
            if not Mul (C (C'First + J - 1), Seq (Seq'First + I - J), Product)
              or else not Add (Sum, Product, Sum)
            then
               return (Ok => False, Failure => Overflow_Error (Reason));
            end if;
         end loop;
         if Sum /= Seq (Seq'First + I) then
            return (Ok => True, Found => False, Length => 0);
         end if;
      end loop;
      return (Ok => True, Found => True, Length => C'Length);
   end Verify;

   function Guess_Linear_Recurrence
     (Seq : I128_Array; Out_C : in out I128_Array; Work : in out U64_Array)
      return Guess_Result
   is
      N : constant Natural := Seq'Length;
      W : constant Integer := Work'First;
   begin
      if Out_C'Length < N then
         return (Ok => False, Failure => Invalid ("out", "buffer too short"));
      end if;
      if Work'Length < 5 * N + 2 then
         return (Ok => False, Failure => Invalid ("work", "buffer too short"));
      end if;
      declare
         Reduced : U64_Array renames Work (W .. W + N - 1);
         Coeffs  : U64_Array renames Work (W + N .. W + 2 * N - 1);
         Scratch : U64_Array renames Work (W + 2 * N .. W + 4 * N + 1);
         Saved   : U64_Array renames Work (W + 4 * N + 2 .. W + 5 * N + 1);
         L1, L2  : Ricemath_Sequences.Berlekamp_Massey.Length_Result;
         Inverse : U64;
      begin
         Reduce (Seq, P1, Reduced);
         L1 := Berlekamp_Massey (Reduced, P1, Coeffs, Scratch);
         if not L1.Ok then
            return (Ok => False, Failure => L1.Failure);
         elsif L1.Length > N / 2 then
            return (Ok => True, Found => False, Length => 0);
         end if;
         for I in 0 .. L1.Length - 1 loop
            Saved (Saved'First + I) := Coeffs (Coeffs'First + I);
         end loop;
         Reduce (Seq, P2, Reduced);
         L2 := Berlekamp_Massey (Reduced, P2, Coeffs, Scratch);
         if not L2.Ok then
            return (Ok => False, Failure => L2.Failure);
         elsif L2.Length /= L1.Length then
            return (Ok => True, Found => False, Length => 0);
         end if;
         Inverse := Pow_Mod (P1 mod P2, P2 - 2, P2);
         for I in 0 .. L1.Length - 1 loop
            Out_C (Out_C'First + I) :=
              Lift
                (Saved (Saved'First + I), Coeffs (Coeffs'First + I), Inverse);
         end loop;
         return
           Verify (Seq, Out_C (Out_C'First .. Out_C'First + L1.Length - 1));
      end;
   end Guess_Linear_Recurrence;

end Ricemath_Sequences.Guess;
