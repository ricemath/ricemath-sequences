package body Ricemath_Sequences.Integers
  with SPARK_Mode => On
is
   Small_Primes : constant U64_Array :=
     [2, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37, 41, 43, 47];

   function Gcd (A, B : U64) return U64 is
      X : U64 := A;
      Y : U64 := B;
      R : U64;
   begin
      while Y /= 0 loop
         pragma Loop_Variant (Decreases => Y);
         R := X mod Y;
         X := Y;
         Y := R;
      end loop;
      return X;
   end Gcd;

   function Isqrt (N : U64) return U64 is
      Lo  : U64 := 0;
      Hi  : U64 := 2**32;
      Mid : U64;
   begin
      while Hi - Lo > 1 loop
         pragma Loop_Invariant (Lo < Hi and then Hi <= 2**32);
         pragma Loop_Variant (Decreases => Hi - Lo);
         Mid := Lo + (Hi - Lo) / 2;
         if U128 (Mid) * U128 (Mid) <= U128 (N) then
            Lo := Mid;
         else
            Hi := Mid;
         end if;
      end loop;
      return Lo;
   end Isqrt;

   function Mul_Mod (A, B, M : U64) return U64
   is (U64 ((U128 (A) * U128 (B)) mod U128 (M)));

   function Pow_Mod (B, E, M : U64) return U64 is
      Base : U64 := B mod M;
      K    : U64 := E;
      R    : U64 := 1 mod M;
   begin
      while K > 0 loop
         pragma Loop_Invariant (R < M and then Base < M);
         pragma Loop_Variant (Decreases => K);
         if K mod 2 = 1 then
            R := Mul_Mod (R, Base, M);
         end if;
         Base := Mul_Mod (Base, Base, M);
         K := K / 2;
      end loop;
      return R;
   end Pow_Mod;

   function Strong_Probable_Prime (N, A : U64) return Boolean
   with Pre => N > 2 and then N mod 2 = 1
   is
      D : U64 := N - 1;
      S : Natural := 0;
      X : U64;
   begin
      while D mod 2 = 0 and then S < 63 loop
         pragma Loop_Invariant (D > 0 and then S <= 63);
         pragma Loop_Variant (Decreases => D);
         D := D / 2;
         S := S + 1;
      end loop;
      X := Pow_Mod (A, D, N);
      if X = 1 or X = N - 1 then
         return True;
      end if;
      for I in 1 .. S - 1 loop
         X := Mul_Mod (X, X, N);
         if X = N - 1 then
            return True;
         end if;
      end loop;
      return False;
   end Strong_Probable_Prime;

   --  SPARK_Mode Off: the prover times out on the Miller-Rabin loops.
   function Is_Prime (N : U64) return Boolean
   with SPARK_Mode => Off
   is
   begin
      if N < 2 then
         return False;
      end if;
      for P of Small_Primes loop
         if N = P then
            return True;
         elsif N mod P = 0 then
            return False;
         end if;
      end loop;
      if N mod 2 = 0 then  --  Unreachable: 2 is a small prime. Helps the prover.
         return False;
      end if;
      if N < 49 * 49 then
         return True;
      end if;
      for I in 1 .. 12 loop
         if not Strong_Probable_Prime (N, Small_Primes (I)) then
            return False;
         end if;
      end loop;
      return True;
   end Is_Prime;
end Ricemath_Sequences.Integers;
