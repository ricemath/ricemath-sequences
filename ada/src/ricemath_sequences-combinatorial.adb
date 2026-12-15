package body Ricemath_Sequences.Combinatorial
  with SPARK_Mode => Off  --  Same reason as the spec.
is

   Reason : constant String := "the number does not fit the output type";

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

   --  A * B / C with the gcd reduction of the Rust checked_mul_div.
   procedure Mul_Div (A, B, C : U128; Ok : out Boolean; R : out U128) is
      G  : constant U128 := Gcd128 (A, C);
      A1 : U128;
      C1 : U128;
      B1 : U128;
   begin
      R := 0;
      Ok := False;
      if G = 0 then
         return;
      end if;
      A1 := A / G;
      C1 := C / G;
      if C1 = 0 then
         return;
      end if;
      B1 := B / C1;
      if A1 /= 0 and then B1 > U128'Last / A1 then
         return;
      end if;
      R := A1 * B1;
      Ok := True;
   end Mul_Div;

   function Binomial (N, K : U64) return Count_Result is
      Kk : constant U64 := (if K > N then 0 else U64'Min (K, N - K));
      R  : U128 := 1;
      Ok : Boolean;
   begin
      if K > N then
         return (Ok => True, Value => 0);
      end if;
      for I in 1 .. Kk loop
         Mul_Div (R, U128 (N - Kk + I), U128 (I), Ok, R);
         if not Ok then
            return Fail;
         end if;
      end loop;
      return (Ok => True, Value => R);
   end Binomial;

   function Catalan (N : U32) return Count_Result is
      C  : U128 := 1;
      Ok : Boolean;
   begin
      if N > 1000 then
         return Fail;
      end if;
      for M in 1 .. U128 (N) loop
         Mul_Div (C, 4 * M - 2, M + 1, Ok, C);
         if not Ok then
            return Fail;
         end if;
      end loop;
      return (Ok => True, Value => C);
   end Catalan;

   function Bell (N : U32) return Count_Result is
      Row   : array (0 .. 63) of U128 := [0 => 1, others => 0];
      Last  : U128 := 1;
      Left  : U128;
      Above : U128;
   begin
      if N >= 64 then
         return Fail;
      end if;
      for M in 0 .. Integer (N) - 2 loop
         Left := Last;
         for S in 0 .. M loop
            Above := Row (S);
            Row (S) := Left;
            if Left > U128'Last - Above then
               return Fail;
            end if;
            Left := Left + Above;
         end loop;
         Row (M + 1) := Left;
         Last := Left;
      end loop;
      return (Ok => True, Value => Last);
   end Bell;

   function Stirling_Band (N, K : U32; First : Boolean) return Count_Result is
      Work   : array (1 .. 128) of U128 := [others => 0];
      Result : U128 := 1;
      Prev   : U128;
      Coef   : U128;
      Width  : Natural;
   begin
      if N > 65_535 then
         return
           (Ok => False, Failure => Invalid ("n", "must be at most 65535"));
      end if;
      if K > N then
         return (Ok => True, Value => 0);
      end if;
      if K = 0 then
         return (Ok => True, Value => (if N = 0 then 1 else 0));
      end if;
      if not First and then K = 1 then
         return (Ok => True, Value => 1);
      end if;
      if N - K >= (if First then 35 else 128) then
         return Fail;
      end if;
      Width := Natural (N - K);
      for J in 1 .. K loop
         Prev := 1;
         for D in 1 .. Width loop
            Coef := (if First then U128 (J) + U128 (D) - 1 else U128 (J));
            if Prev /= 0 and then Coef > U128'Last / Prev then
               return Fail;
            end if;
            Coef := Coef * Prev;
            if Work (D) > U128'Last - Coef then
               return Fail;
            end if;
            Work (D) := Work (D) + Coef;
            Prev := Work (D);
         end loop;
         Result := Prev;
      end loop;
      return (Ok => True, Value => Result);
   end Stirling_Band;

   function Stirling2 (N, K : U32) return Count_Result
   is (Stirling_Band (N, K, False));

   function Stirling1 (N, K : U32) return Count_Result
   is (Stirling_Band (N, K, True));

end Ricemath_Sequences.Combinatorial;
