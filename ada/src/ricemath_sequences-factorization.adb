package body Ricemath_Sequences.Factorization
  with SPARK_Mode => Off  --  Same reason as the spec.
is

   Small_Primes : constant array (1 .. 25) of U128 :=
     [2,
      3,
      5,
      7,
      11,
      13,
      17,
      19,
      23,
      29,
      31,
      37,
      41,
      43,
      47,
      53,
      59,
      61,
      67,
      71,
      73,
      79,
      83,
      89,
      97];

   Two_64 : constant U128 := 2**64;

   Max_Pairs : constant := 26;

   function Add_Mod (A, B, M : U128) return U128 is
      S : constant U128 := A + B;  --  wraps; A, B < M
   begin
      if S < A or else S >= M then
         return S - M;
      else
         return S;
      end if;
   end Add_Mod;

   function Sub_Mod (A, B, M : U128) return U128
   is (if A >= B then A - B else M - (B - A));

   --  A * B mod M for A, B < M, exact for every u128 (double and add).
   function Mul_Mod (A, B, M : U128) return U128 is
      Acc : U128 := 0;
   begin
      if A < Two_64 and then B < Two_64 and then M <= Two_64 - 1 then
         return U128 (Integers.Mul_Mod (U64 (A), U64 (B), U64 (M)));
      end if;
      for Bit in reverse 0 .. 127 loop
         Acc := Add_Mod (Acc, Acc, M);
         if (B / 2**Bit) mod 2 = 1 then
            Acc := Add_Mod (Acc, A, M);
         end if;
      end loop;
      return Acc;
   end Mul_Mod;

   function Pow_Mod (Base, Exp, M : U128) return U128 is
      R : U128 := 1 mod M;
      B : U128 := Base mod M;
      E : U128 := Exp;
   begin
      while E > 0 loop
         if E mod 2 = 1 then
            R := Mul_Mod (R, B, M);
         end if;
         B := Mul_Mod (B, B, M);
         E := E / 2;
      end loop;
      return R;
   end Pow_Mod;

   function Half_Mod (X, N : U128) return U128
   is (if X mod 2 = 0 then X / 2 else X / 2 + N / 2 + 1);

   function Gcd_128 (A, B : U128) return U128 is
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
   end Gcd_128;

   function Isqrt_128 (N : U128) return U128 is
      Lo  : U128 := 0;
      Hi  : U128 := Two_64 - 1;
      Mid : U128;
   begin
      while Lo < Hi loop
         Mid := Lo + (Hi - Lo + 1) / 2;
         if Mid * Mid <= N then
            Lo := Mid;
         else
            Hi := Mid - 1;
         end if;
      end loop;
      return Lo;
   end Isqrt_128;

   function Trailing_Zeros (X : U128) return Natural is
      V : U128 := X;
      K : Natural := 0;
   begin
      while V mod 2 = 0 loop
         V := V / 2;
         K := K + 1;
      end loop;
      return K;
   end Trailing_Zeros;

   --  The Jacobi symbol (A / N) for odd N.
   function Jacobi (A : Integer; N : U128) return Integer is
      T    : Integer := 1;
      M    : U128 := N;
      X    : U128 := U128 (abs (Long_Long_Integer (A))) mod N;
      Swap : U128;
   begin
      if A < 0 and then M mod 4 = 3 then
         T := -T;
      end if;
      while X /= 0 loop
         while X mod 2 = 0 loop
            X := X / 2;
            if M mod 8 in 3 | 5 then
               T := -T;
            end if;
         end loop;
         Swap := X;
         X := M;
         M := Swap;
         if X mod 4 = 3 and then M mod 4 = 3 then
            T := -T;
         end if;
         X := X mod M;
      end loop;
      return (if M = 1 then T else 0);
   end Jacobi;

   function Strong_Base2 (N : U128) return Boolean is
      S : constant Natural := Trailing_Zeros (N - 1);
      D : constant U128 := (N - 1) / 2**S;
      X : U128 := Pow_Mod (2, D, N);
   begin
      if X = 1 or else X = N - 1 then
         return True;
      end if;
      for Unused in 2 .. S loop
         X := Mul_Mod (X, X, N);
         if X = N - 1 then
            return True;
         end if;
      end loop;
      return False;
   end Strong_Base2;

   function Signed_Mod (V : Integer; N : U128) return U128 is
      M : constant U128 := U128 (abs (Long_Long_Integer (V))) mod N;
   begin
      return (if V >= 0 then M else Sub_Mod (0, M, N));
   end Signed_Mod;

   --  The strong Lucas test with the parameters of Selfridge; N odd, not a square.
   function Strong_Lucas (N : U128) return Boolean is
      D : Integer := 5;
      J : Integer;
   begin
      loop
         J := Jacobi (D, N);
         if J = -1 then
            exit;
         elsif J = 0 and then U128 (abs D) /= N then
            return False;
         end if;
         D := (if D > 0 then -(D + 2) else -D + 2);
      end loop;
      declare
         Dm     : constant U128 := Signed_Mod (D, N);
         Qm     : constant U128 := Signed_Mod ((1 - D) / 4, N);
         K      : constant U128 := N + 1;
         S      : constant Natural := Trailing_Zeros (K);
         E      : constant U128 := K / 2**S;
         U      : U128 := 1;
         V      : U128 := 1;
         Qk     : U128 := Qm;
         Top    : Natural := 0;
         NU, NV : U128;
      begin
         while E / 2**(Top + 1) > 0 loop
            Top := Top + 1;
         end loop;
         for Bit in reverse 0 .. Top - 1 loop
            U := Mul_Mod (U, V, N);
            V := Sub_Mod (Mul_Mod (V, V, N), Add_Mod (Qk, Qk, N), N);
            Qk := Mul_Mod (Qk, Qk, N);
            if (E / 2**Bit) mod 2 = 1 then
               NU := Half_Mod (Add_Mod (U, V, N), N);
               NV := Half_Mod (Add_Mod (Mul_Mod (Dm, U, N), V, N), N);
               U := NU;
               V := NV;
               Qk := Mul_Mod (Qk, Qm, N);
            end if;
         end loop;
         if U = 0 or else V = 0 then
            return True;
         end if;
         for Unused in 2 .. S loop
            V := Sub_Mod (Mul_Mod (V, V, N), Add_Mod (Qk, Qk, N), N);
            Qk := Mul_Mod (Qk, Qk, N);
            if V = 0 then
               return True;
            end if;
         end loop;
         return False;
      end;
   end Strong_Lucas;

   function Is_Prime_U128 (N : U128) return Prime_Test is
      R : U128;
   begin
      if N < Two_64 then
         return (if Integers.Is_Prime (U64 (N)) then Prime else Composite);
      end if;
      for P of Small_Primes loop
         if N mod P = 0 then
            return Composite;
         end if;
      end loop;
      R := Isqrt_128 (N);
      if R * R = N or else not Strong_Base2 (N) or else not Strong_Lucas (N)
      then
         return Composite;
      end if;
      return Probable_Prime;
   end Is_Prime_U128;

   --  An ordered list of the primes found; the capacity is Max_Pairs.
   type Work_List is array (1 .. Max_Pairs) of Prime_Power_128;

   --  Adds one P to the list; False when the list is full or the caller limit is hit.
   procedure Insert
     (List  : in out Work_List;
      Len   : in out Natural;
      Limit : Natural;
      P     : U128;
      Ok    : out Boolean)
   is
      I : Natural := 1;
   begin
      Ok := True;
      while I <= Len loop
         if List (I).Prime = P then
            List (I).Exponent := List (I).Exponent + 1;
            return;
         elsif List (I).Prime > P then
            exit;
         end if;
         I := I + 1;
      end loop;
      if Len >= Limit or else Len >= Max_Pairs then
         Ok := False;
         return;
      end if;
      for K in reverse I .. Len loop
         List (K + 1) := List (K);
      end loop;
      List (I) := (Prime => P, Exponent => 1);
      Len := Len + 1;
   end Insert;

   function Abs_Diff (A, B : U128) return U128
   is (if A > B then A - B else B - A);

   --  A divisor of the odd composite N by the cycle search of Brent;
   --  Found is False when Steps ran out.
   function Rho (N : U128; Steps : in out U64; Found : out Boolean) return U128
   is
      C              : U128 := 1;
      Y, X, Ys, Q, G : U128;
      R              : U128;
      K              : U128;
      M              : U128;

      function F (V : U128) return U128
      is (Add_Mod (Mul_Mod (V, V, N), C mod N, N));
   begin
      Found := False;
      loop
         Y := 2;
         R := 1;
         Q := 1;
         G := 1;
         X := Y;
         Ys := Y;
         while G = 1 loop
            X := Y;
            for Unused in 1 .. R loop
               Y := F (Y);
            end loop;
            K := 0;
            while K < R and then G = 1 loop
               Ys := Y;
               M := U128'Min (64, R - K);
               for Unused in 1 .. M loop
                  if Steps = 0 then
                     return 0;
                  end if;
                  Steps := Steps - 1;
                  Y := F (Y);
                  Q := Mul_Mod (Q, Abs_Diff (X, Y), N);
               end loop;
               G := Gcd_128 (Q, N);
               K := K + 64;
            end loop;
            R := R * 2;
         end loop;
         if G = N then
            loop
               if Steps = 0 then
                  return 0;
               end if;
               Steps := Steps - 1;
               Ys := F (Ys);
               G := Gcd_128 (Abs_Diff (X, Ys), N);
               exit when G > 1;
            end loop;
         end if;
         if G /= N then
            Found := True;
            return G;
         end if;
         C := C + 1;
      end loop;
   end Rho;

   --  The shared work of Factor and Factor_U128.
   procedure Split
     (N         : U128;
      Max_Steps : U64;
      Limit     : Natural;
      List      : out Work_List;
      Len       : out Natural;
      Rest      : out U128;
      Ok        : out Boolean)
   is
      Stack : array (1 .. 130) of U128 := [others => 0];
      Top   : Natural := 1;
      Steps : U64 := Max_Steps;
      M     : U128;
      D     : U128;
      R     : U128;
      Found : Boolean;
   begin
      List := [others => (Prime => 0, Exponent => 0)];
      Len := 0;
      Rest := 1;
      Ok := True;
      Stack (1) := N;
      while Top > 0 loop
         M := Stack (Top);
         Top := Top - 1;
         for P of Small_Primes loop
            while M mod P = 0 loop
               M := M / P;
               Insert (List, Len, Limit, P, Ok);
               if not Ok then
                  return;
               end if;
            end loop;
         end loop;
         if M /= 1 then
            if Is_Prime_U128 (M) /= Composite then
               Insert (List, Len, Limit, M, Ok);
               if not Ok then
                  return;
               end if;
            else
               R := Isqrt_128 (M);
               if R * R = M then
                  D := R;
                  Found := True;
               else
                  D := Rho (M, Steps, Found);
               end if;
               if Found then
                  Top := Top + 1;
                  Stack (Top) := D;
                  Top := Top + 1;
                  Stack (Top) := M / D;
               else
                  Rest := Rest * M;
               end if;
            end if;
         end if;
      end loop;
   end Split;

   function Too_Short return Error
   is (Invalid ("out", "out is shorter than the number of primes"));

   function Factor
     (N : U64; Output : in out Prime_Power_64_Array) return Factor_Result
   is
      List  : Work_List;
      Len   : Natural;
      Rest  : U128;
      Ok    : Boolean;
      First : constant Integer := Output'First;
   begin
      if N = 0 then
         return
           (Ok => False, Failure => Invalid ("n", "n must be at least 1"));
      end if;
      Split (U128 (N), U64'Last, Output'Length, List, Len, Rest, Ok);
      if not Ok then
         return (Ok => False, Failure => Too_Short);
      end if;
      for I in 1 .. Len loop
         Output (First + I - 1) :=
           (Prime => U64 (List (I).Prime), Exponent => List (I).Exponent);
      end loop;
      return (Ok => True, Count => Len);
   end Factor;

   function Factor_U128
     (N : U128; Max_Steps : U64; Output : in out Prime_Power_128_Array)
      return Factor_128_Result
   is
      List  : Work_List;
      Len   : Natural;
      Rest  : U128;
      Ok    : Boolean;
      First : constant Integer := Output'First;
   begin
      if N = 0 then
         return
           (Ok => False, Failure => Invalid ("n", "n must be at least 1"));
      end if;
      Split (N, Max_Steps, Output'Length, List, Len, Rest, Ok);
      if not Ok then
         return (Ok => False, Failure => Too_Short);
      end if;
      for I in 1 .. Len loop
         Output (First + I - 1) := List (I);
      end loop;
      return (Ok => True, Count => Len, Rest => Rest);
   end Factor_U128;

   function Radical (N : U64) return Radical_Result is
      Pairs  : Prime_Power_64_Array (1 .. 15);
      Result : constant Factor_Result := Factor (N, Pairs);
      Value  : U64 := 1;
   begin
      if not Result.Ok then
         return (Ok => False, Failure => Result.Failure);
      end if;
      for I in 1 .. Result.Count loop
         Value := Value * Pairs (I).Prime;
      end loop;
      return (Ok => True, Value => Value);
   end Radical;

   --  The natural logarithm of x >= 1 (series of the atanh form).
   function Ln_U64 (X : U64) return Long_Float is
      Hi                    : constant U64 := X / 2**32;
      Lo                    : constant U64 := X mod 2**32;
      Xf                    : constant Long_Float :=
        Long_Float (Hi) * 4_294_967_296.0 + Long_Float (Lo);
      E                     : Integer := Long_Float'Exponent (Xf) - 1;
      M                     : Long_Float := Long_Float'Fraction (Xf) * 2.0;
      S, S2, Term, Total, K : Long_Float;
   begin
      if M > 1.414_213_562_373_095_048_80 then
         M := M / 2.0;
         E := E + 1;
      end if;
      S := (M - 1.0) / (M + 1.0);
      S2 := S * S;
      Term := S;
      Total := 0.0;
      K := 1.0;
      for Unused in 1 .. 16 loop
         Total := Total + Term / K;
         Term := Term * S2;
         K := K + 2.0;
      end loop;
      return Long_Float (E) * 0.693_147_180_559_945_309_42 + 2.0 * Total;
   end Ln_U64;

   function Abc_Quality (A, B, C : U64) return Long_Float_Results.Result is
      Ra, Rb, Rc : Radical_Result;
   begin
      if A = 0 then
         return
           Long_Float_Results.Failed (Invalid ("a", "a must be at least 1"));
      end if;
      if B = 0 then
         return
           Long_Float_Results.Failed (Invalid ("b", "b must be at least 1"));
      end if;
      if A > U64'Last - B then
         return
           Long_Float_Results.Failed
             (Overflow_Error ("a + b does not fit a u64"));
      end if;
      if A + B /= C then
         return
           Long_Float_Results.Failed (Invalid ("c", "c must equal a + b"));
      end if;
      if Integers.Gcd (A, B) /= 1 then
         return
           Long_Float_Results.Failed
             (Invalid ("b", "a and b must be coprime"));
      end if;
      Ra := Radical (A);
      Rb := Radical (B);
      Rc := Radical (C);
      return
        Long_Float_Results.Success
          (Ln_U64 (C)
           / (Ln_U64 (Ra.Value) + Ln_U64 (Rb.Value) + Ln_U64 (Rc.Value)));
   end Abc_Quality;

end Ricemath_Sequences.Factorization;
