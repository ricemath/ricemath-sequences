package body Ricemath_Sequences.Fibonacci
  with SPARK_Mode => Off  --  Same reason as the spec.
is

   Reason : constant String := "the term does not fit the output type";

   function Term (A0, A1 : U128; N : U32; Ok : out Boolean) return U128 is
      A : U128 := A0;
      B : U128 := A1;
      C : U128;
   begin
      Ok := True;
      if N = 0 then
         return A0;
      end if;
      for I in 2 .. N loop
         if A > U128'Last - B then
            Ok := False;
            return 0;
         end if;
         C := A + B;
         A := B;
         B := C;
      end loop;
      return B;
   end Term;

   function Make (A0, A1 : U128; N : U32) return Count_Result is
      Ok : Boolean;
      V  : constant U128 := Term (A0, A1, N, Ok);
   begin
      if not Ok then
         return (Ok => False, Failure => Overflow_Error (Reason));
      end if;
      return (Ok => True, Value => V);
   end Make;

   function Fibonacci (N : U32) return Count_Result
   is (Make (0, 1, N));

   function Lucas (N : U32) return Count_Result
   is (Make (2, 1, N));

   function Fibonacci_Into (Output : in out U128_Array) return Fill_Result is
      A    : U128 := 0;
      B    : U128 := 1;
      A_Ok : Boolean := True;
      B_Ok : Boolean := True;
      C    : U128 := 0;
      C_Ok : Boolean;
   begin
      for Slot of Output loop
         if not A_Ok then
            return (Ok => False, Failure => Overflow_Error (Reason));
         end if;
         Slot := A;
         C_Ok := B_Ok and then A <= U128'Last - B;
         if C_Ok then
            C := A + B;
         end if;
         A := B;
         A_Ok := B_Ok;
         B := C;
         B_Ok := C_Ok;
      end loop;
      return (Ok => True);
   end Fibonacci_Into;

   function Fibonacci_Index (X : U128) return Index_Result is
      A : U128 := 0;
      B : U128 := 1;
      C : U128;
      N : U32 := 0;
   begin
      loop
         if A = X then
            return (Found => True, Index => N);
         end if;
         if A > X then
            return (Found => False);
         end if;
         if A > U128'Last - B then
            --  B = F(186) is the last term in u128: compare it, then stop.
            if B = X then
               return (Found => True, Index => N + 1);
            end if;
            return (Found => False);
         end if;
         C := A + B;
         A := B;
         B := C;
         N := N + 1;
      end loop;
   end Fibonacci_Index;

end Ricemath_Sequences.Fibonacci;
