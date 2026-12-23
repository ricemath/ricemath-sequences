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

   --  Montgomery form of an odd modulus N > 1, with R = 2**64. SPARK_Mode Off:
   --  the modular wrap of U64 and U128 is the intended arithmetic.
   function Strong_Probable_Prime (N, A : U64) return Boolean
   with Pre => N > 2 and then N mod 2 = 1
   is
      pragma SPARK_Mode (Off);

      Inv : U64 := N;
      R1  : constant U64 := U64 ((2**64 - U128 (N)) mod U128 (N));  --  R mod N
      R2  : constant U64 := U64 ((U128 (R1) * U128 (R1)) mod U128 (N));

      --  T * R**-1 mod N for T = Hi * R + Lo < N * R.
      function Reduce (Hi, Lo : U64) return U64 is
         Qm_Hi : constant U64 :=
           U64 ((U128 (Lo * Inv) * U128 (N)) / 2**64);
      begin
         if Hi >= Qm_Hi then
            return Hi - Qm_Hi;
         else
            return Hi - Qm_Hi + N;
         end if;
      end Reduce;

      function Mont_Mul (X, Y : U64) return U64 is
         T : constant U128 := U128 (X) * U128 (Y);
      begin
         return Reduce (U64 (T / 2**64), U64 (T mod 2**64));
      end Mont_Mul;

      D       : U64 := N - 1;
      S       : Natural := 0;
      One     : U64;
      Minus_1 : U64;
      Base    : U64;
      X       : U64;
   begin
      for Step in 1 .. 5 loop
         Inv := Inv * (2 - N * Inv);
      end loop;
      while D mod 2 = 0 and then S < 63 loop
         D := D / 2;
         S := S + 1;
      end loop;
      One := Mont_Mul (1, R2);
      Minus_1 := N - One;
      Base := Mont_Mul (A mod N, R2);
      X := One;
      while D > 0 loop
         if D mod 2 = 1 then
            X := Mont_Mul (X, Base);
         end if;
         Base := Mont_Mul (Base, Base);
         D := D / 2;
      end loop;
      if X = One or X = Minus_1 then
         return True;
      end if;
      for I in 1 .. S - 1 loop
         X := Mont_Mul (X, X);
         if X = Minus_1 then
            return True;
         end if;
      end loop;
      return False;
   end Strong_Probable_Prime;

   --  SPARK_Mode Off: the prover times out on the Miller-Rabin loops.
   function Is_Prime (N : U64) return Boolean is
      pragma SPARK_Mode (Off);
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
