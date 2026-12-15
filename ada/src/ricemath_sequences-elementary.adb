package body Ricemath_Sequences.Elementary
  with SPARK_Mode => Off  --  Same reason as the spec.
is

   Reason : constant String := "the term does not fit the output type";

   function Fail return Count_Result
   is (Ok => False, Failure => Overflow_Error (Reason));

   function Bad_Sides return Error
   is (Invalid ("s", "must be at least 3"));

   --  R := A * B; Ok becomes False when the product does not fit u128.
   procedure Mul (A, B : U128; R : out U128; Ok : in out Boolean) is
   begin
      if A /= 0 and then B > U128'Last / A then
         Ok := False;
         R := 0;
      else
         R := A * B;
      end if;
   end Mul;

   function Isqrt128 (N : U128) return U128 is
      X : U128 := 2**64;
      Y : U128;
   begin
      if N = 0 then
         return 0;
      end if;
      loop
         Y := (X + N / X) / 2;
         exit when Y >= X;
         X := Y;
      end loop;
      return X;
   end Isqrt128;

   function Factorial (N : U32) return Count_Result is
      V  : U128 := 1;
      Ok : Boolean := True;
   begin
      for K in 2 .. U128 (N) loop
         Mul (V, K, V, Ok);
         if not Ok then
            return Fail;
         end if;
      end loop;
      return (Ok => True, Value => V);
   end Factorial;

   function Double_Factorial (N : U32) return Count_Result is
      V  : U128 := 1;
      K  : U128 := 2 - U128 (N mod 2);
      Ok : Boolean := True;
   begin
      while K <= U128 (N) loop
         Mul (V, K, V, Ok);
         if not Ok then
            return Fail;
         end if;
         K := K + 2;
      end loop;
      return (Ok => True, Value => V);
   end Double_Factorial;

   function Subfactorial (N : U32) return Count_Result is
      V  : U128 := 1;
      Ok : Boolean := True;
   begin
      for K in 1 .. U128 (N) loop
         Mul (V, K, V, Ok);
         if not Ok then
            return Fail;
         end if;
         if K mod 2 = 0 then
            if V = U128'Last then
               return Fail;
            end if;
            V := V + 1;
         else
            if V = 0 then
               return Fail;
            end if;
            V := V - 1;
         end if;
      end loop;
      return (Ok => True, Value => V);
   end Subfactorial;

   function Pairs (N : U128; Ok : out Boolean) return U128 is
      Half : constant U128 := (if N mod 2 = 0 then N / 2 else N);
      Rest : constant U128 := (if N mod 2 = 0 then N - 1 else (N - 1) / 2);
      V    : U128;
   begin
      Ok := True;
      if N = 0 then
         return 0;
      end if;
      Mul (Half, Rest, V, Ok);
      return V;
   end Pairs;

   function Triples (N : U128; Ok : out Boolean) return U128 is
      F : array (1 .. 3) of U128;
      V : U128 := 1;
   begin
      Ok := True;
      if N = 0 then
         return 0;
      end if;
      if N = U128'Last then
         Ok := False;
         return 0;
      end if;
      F := [N + 1, N, N - 1];
      for D in 2 .. 3 loop
         for I in F'Range loop
            if F (I) mod U128 (D) = 0 then
               F (I) := F (I) / U128 (D);
               exit;
            end if;
         end loop;
      end loop;
      for I in F'Range loop
         Mul (V, F (I), V, Ok);
      end loop;
      return V;
   end Triples;

   function Polygonal (S : U32; N : U64) return Count_Result is
      Ok : Boolean;
      V  : U128 := Pairs (U128 (N), Ok);
   begin
      if S < 3 then
         return (Ok => False, Failure => Bad_Sides);
      end if;
      if Ok then
         Mul (V, U128 (S - 2), V, Ok);
      end if;
      if not Ok or else V > U128'Last - U128 (N) then
         return Fail;
      end if;
      return (Ok => True, Value => V + U128 (N));
   end Polygonal;

   function Pyramidal (S : U32; N : U64) return Count_Result is
      Ok1  : Boolean;
      Ok2  : Boolean;
      Base : constant U128 := Pairs (U128 (N) + 1, Ok1);
      V    : U128 := Triples (U128 (N), Ok2);
   begin
      if S < 3 then
         return (Ok => False, Failure => Bad_Sides);
      end if;
      if Ok2 then
         Mul (V, U128 (S - 2), V, Ok2);
      end if;
      if not Ok1 or else not Ok2 or else V > U128'Last - Base then
         return Fail;
      end if;
      return (Ok => True, Value => V + Base);
   end Pyramidal;

   function Polygonal_Index (S : U32; X : U64) return Index_Result is
      Offset : constant Long_Long_Integer := Long_Long_Integer (S) - 4;
      Square : constant U128 := U128 (abs Offset) ** 2;
      Den    : constant Long_Long_Integer := 2 * (Long_Long_Integer (S) - 2);
      D      : U128;
      Root   : U128;
      Num    : Long_Long_Integer;
   begin
      if S < 3 then
         return (Ok => False, Failure => Bad_Sides);
      end if;
      if X = 0 then
         return (Ok => True, Found => True, Index => 0);
      end if;
      D := Square + 8 * U128 (S - 2) * U128 (X);
      Root := Isqrt128 (D);
      --  D < 2**100, so the root fits Long_Long_Integer.
      Num := Long_Long_Integer (Root) + Offset;
      if Root * Root /= D or else Num rem Den /= 0 or else Num < 0 then
         return (Ok => True, Found => False, Index => 0);
      end if;
      return (Ok => True, Found => True, Index => U64 (Num / Den));
   end Polygonal_Index;

end Ricemath_Sequences.Elementary;
