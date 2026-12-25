package body Ricemath_Sequences.Named_Numbers
  with SPARK_Mode => Off  --  Same reason as the spec.
is

   use type Ricemath_Sequences.Combinatorial.U32;
   use type Ricemath_Sequences.Euler_Transform.I128;

   Reason    : constant String := "the number does not fit the output type";
   Named_Max : constant := 200;

   function Fail return Count_Result
   is (Ok => False, Failure => Overflow_Error (Reason));

   function Gcd128 (A, B : U128) return U128 is
      X : U128 := A;
      Y : U128 := B;
      T : U128;
   begin
      while Y /= 0 loop
         T := X mod Y;
         X := Y;
         Y := T;
      end loop;
      return X;
   end Gcd128;

   function Mul_Checked (A, B : U128; Product : out U128) return Boolean is
   begin
      Product := 0;
      if A /= 0 and then B > U128'Last / A then
         return False;
      end if;
      Product := A * B;
      return True;
   end Mul_Checked;

   --  The sum of C(top (k), 2k) Catalan (k) for k = 0 .. Last, with a 129th carry bit.
   procedure Sum_Terms
     (N      : U32;
      Plus_K : Boolean;
      Last   : U32;
      Sum    : out U128;
      Carry  : out Boolean;
      Ok     : out Boolean)
   is
      Carries : Natural := 0;
      Term    : U128;
   begin
      Sum := 0;
      Carry := False;
      Ok := False;
      if N > Named_Max then
         return;
      end if;
      for K in 0 .. Last loop
         declare
            Top : constant U64 := U64 (N) + (if Plus_K then U64 (K) else 0);
            B   : constant Count_Result :=
              Ricemath_Sequences.Combinatorial.Binomial (Top, 2 * U64 (K));
            C   : constant Count_Result :=
              Ricemath_Sequences.Combinatorial.Catalan (K);
         begin
            if not B.Ok
              or else not C.Ok
              or else not Mul_Checked (B.Value, C.Value, Term)
            then
               return;
            end if;
         end;
         Sum := Sum + Term;
         if Sum < Term then
            Carries := Carries + 1;
         end if;
      end loop;
      if Carries > 1 then
         return;
      end if;
      Carry := Carries = 1;
      Ok := True;
   end Sum_Terms;

   function Motzkin (N : U32) return Count_Result is
      Sum   : U128;
      Carry : Boolean;
      Ok    : Boolean;
   begin
      Sum_Terms (N, False, N / 2, Sum, Carry, Ok);
      return
        (if Ok and then not Carry then (Ok => True, Value => Sum) else Fail);
   end Motzkin;

   function Schroeder_Large (N : U32) return Count_Result is
      Sum   : U128;
      Carry : Boolean;
      Ok    : Boolean;
   begin
      Sum_Terms (N, True, N, Sum, Carry, Ok);
      return
        (if Ok and then not Carry then (Ok => True, Value => Sum) else Fail);
   end Schroeder_Large;

   function Schroeder_Small (N : U32) return Count_Result is
      Sum   : U128;
      Carry : Boolean;
      Ok    : Boolean;
   begin
      if N > Named_Max then
         return Fail;
      elsif N = 0 then
         return (Ok => True, Value => 1);
      end if;
      Sum_Terms (N, True, N, Sum, Carry, Ok);
      if not Ok then
         return Fail;
      end if;
      return (Ok => True, Value => Sum / 2 + (if Carry then 2**127 else 0));
   end Schroeder_Small;

   function Zigzag_Work_Len (N : U32) return U64
   is (2 * (U64 (N) + 1));

   function Short_Work return Error
   is (Invalid ("work", "work needs 2 (n + 1) entries"));

   procedure Zigzag_Value
     (N       : U32;
      Work    : in out U128_Array;
      Value   : out U128;
      Failure : out Error;
      Ok      : out Boolean)
   is
      Width : Positive;
      Sum   : U128;
   begin
      Value := 0;
      Failure := Overflow_Error (Reason);
      Ok := False;
      if N > Named_Max then
         return;
      end if;
      Width := Positive (N + 1);
      if Work'Length < 2 * Width then
         Failure := Short_Work;
         return;
      end if;
      declare
         First  : constant Positive := Work'First;
         --  Row A starts at First and row B at First + Width; both are 0-based by offset.
         A_Base : Integer := First - 1;
         B_Base : Integer := First - 1 + Width;
         Swap   : Integer;
      begin
         Work (A_Base + 1) := 1;
         for M in 1 .. Width - 1 loop
            Sum := 0;
            Work (B_Base + 1) := 0;
            for J in 1 .. M loop
               if Sum > U128'Last - Work (A_Base + M - J + 1) then
                  return;
               end if;
               Sum := Sum + Work (A_Base + M - J + 1);
               Work (B_Base + J + 1) := Sum;
            end loop;
            Swap := A_Base;
            A_Base := B_Base;
            B_Base := Swap;
         end loop;
         Value := Work (A_Base + Width);
         Ok := True;
      end;
   end Zigzag_Value;

   function Zigzag (N : U32; Work : in out U128_Array) return Count_Result is
      Value   : U128;
      Failure : Error;
      Ok      : Boolean;
   begin
      Zigzag_Value (N, Work, Value, Failure, Ok);
      return
        (if Ok
         then (Ok => True, Value => Value)
         else (Ok => False, Failure => Failure));
   end Zigzag;

   function Bernoulli
     (N : U32; Work : in out U128_Array) return Fraction_Result
   is
      Z, Num, P, Den, G : U128;
      Failure           : Error;
      Ok                : Boolean;
      Fail_Result       : constant Fraction_Result :=
        (Ok => False, Failure => Overflow_Error (Reason));
   begin
      if N = 0 then
         return (Ok => True, Numerator => 1, Denominator => 1);
      elsif N = 1 then
         return (Ok => True, Numerator => -1, Denominator => 2);
      elsif N mod 2 = 1 then
         return (Ok => True, Numerator => 0, Denominator => 1);
      elsif N >= 64 then
         return Fail_Result;
      end if;
      Zigzag_Value (N - 1, Work, Z, Failure, Ok);
      if not Ok then
         return (Ok => False, Failure => Failure);
      end if;
      if not Mul_Checked (Z, U128 (N), Num) then
         return Fail_Result;
      end if;
      P := 2**Natural (N);
      if not Mul_Checked (P, P - 1, Den) then
         return Fail_Result;
      end if;
      G := Gcd128 (Num, Den);
      Num := Num / G;
      Den := Den / G;
      if Num > 2**127 - 1 then
         return Fail_Result;
      end if;
      return
        (Ok          => True,
         Numerator   =>
           (if (N / 2) mod 2 = 1 then I128 (Num) else -I128 (Num)),
         Denominator => Den);
   end Bernoulli;

   function Genocchi (N : U32; Work : in out U128_Array) return Signed_Result
   is
      Z, Num, Mag : U128;
      Failure     : Error;
      Ok          : Boolean;
      Fail_Result : constant Signed_Result :=
        (Ok => False, Failure => Overflow_Error (Reason));
   begin
      if N = 1 then
         return (Ok => True, Value => 1);
      elsif N = 0 or else N mod 2 = 1 then
         return (Ok => True, Value => 0);
      end if;
      Zigzag_Value (N - 1, Work, Z, Failure, Ok);
      if not Ok then
         return (Ok => False, Failure => Failure);
      end if;
      if not Mul_Checked (Z, U128 (N), Num) then
         return Fail_Result;
      end if;
      Mag := (if N - 1 >= 128 then 0 else Num / 2**Natural (N - 1));
      if Mag > 2**127 - 1 then
         return Fail_Result;
      end if;
      return
        (Ok    => True,
         Value => (if (N / 2) mod 2 = 1 then -I128 (Mag) else I128 (Mag)));
   end Genocchi;

end Ricemath_Sequences.Named_Numbers;
