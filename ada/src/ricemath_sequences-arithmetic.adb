package body Ricemath_Sequences.Arithmetic
  with SPARK_Mode => Off  --  Same reason as the spec.
is

   Max_Primes : constant := 15;  --  The product of 16 primes exceeds u64.

   type Prime_Power is record
      P : U64 := 0;
      E : U32 := 0;
   end record;

   type Factor_List is array (1 .. Max_Primes) of Prime_Power;

   Bad_N : constant Error := Invalid ("n", "must be at least 1");

   function Fail_Bad_N return Count_Result
   is (Ok => False, Failure => Bad_N);

   function Fail_Overflow return Count_Result
   is (Ok => False, Failure => Overflow_Error ("the sum does not fit u128"));

   --  A nontrivial divisor of the odd composite N by Pollard rho, Floyd cycle.
   function Split (N : U64) return U64 is
      C, X, Y, D : U64;

      function Step (V : U64) return U64
      is ((Mul_Mod (V, V, N) + C) mod N);
   begin
      if N mod 2 = 0 then
         return 2;
      end if;
      C := 1;
      loop
         X := 2;
         Y := 2;
         D := 1;
         while D = 1 loop
            X := Step (X);
            Y := Step (Step (Y));
            D := Gcd ((if X > Y then X - Y else Y - X), N);
         end loop;
         if D /= N then
            return D;
         end if;
         C := C + 1;
      end loop;
   end Split;

   --  Add one prime to the sorted list, or raise its exponent.
   procedure Add (F : in out Factor_List; Count : in out Natural; P : U64) is
      Place : Natural := Count + 1;
   begin
      for I in 1 .. Count loop
         if F (I).P = P then
            F (I).E := F (I).E + 1;
            return;
         elsif F (I).P > P then
            Place := I;
            exit;
         end if;
      end loop;
      for I in reverse Place .. Count loop
         F (I + 1) := F (I);
      end loop;
      F (Place) := (P => P, E => 1);
      Count := Count + 1;
   end Add;

   --  Ascending primes with exponents of N >= 1; Count is the number of primes.
   procedure Factor (N : U64; F : out Factor_List; Count : out Natural) is
      Rest  : U64 := N;
      Stack : array (1 .. 64) of U64 := [others => 1];
      Top   : Natural := 0;
      V, D  : U64;
   begin
      F := [others => (P => 0, E => 0)];
      Count := 0;
      for P in U64 range 2 .. 1_000 loop
         while Rest mod P = 0 loop
            Add (F, Count, P);
            Rest := Rest / P;
         end loop;
      end loop;
      if Rest > 1 then
         Top := 1;
         Stack (1) := Rest;
      end if;
      while Top > 0 loop
         V := Stack (Top);
         Top := Top - 1;
         if Integers.Is_Prime (V) then
            Add (F, Count, V);
         else
            D := Split (V);
            Stack (Top + 1) := D;
            Stack (Top + 2) := V / D;
            Top := Top + 2;
         end if;
      end loop;
   end Factor;

   function Mobius (N : U64) return Mobius_Result is
      F     : Factor_List;
      Count : Natural;
      R     : Integer range -1 .. 1 := 1;
   begin
      if N = 0 then
         return (Ok => False, Failure => Bad_N);
      end if;
      Factor (N, F, Count);
      for I in 1 .. Count loop
         if F (I).E > 1 then
            return (Ok => True, Value => 0);
         end if;
         R := -R;
      end loop;
      return (Ok => True, Value => R);
   end Mobius;

   function Totient (N : U64) return Count_Result is
      F     : Factor_List;
      Count : Natural;
      R     : U128 := 1;
   begin
      if N = 0 then
         return Fail_Bad_N;
      end if;
      Factor (N, F, Count);
      for I in 1 .. Count loop
         for J in 2 .. F (I).E loop
            R := R * U128 (F (I).P);
         end loop;
         R := R * U128 (F (I).P - 1);
      end loop;
      return (Ok => True, Value => R);
   end Totient;

   function Divisor_Count (N : U64) return Count_Result is
      F     : Factor_List;
      Count : Natural;
      R     : U128 := 1;
   begin
      if N = 0 then
         return Fail_Bad_N;
      end if;
      Factor (N, F, Count);
      for I in 1 .. Count loop
         R := R * U128 (F (I).E + 1);
      end loop;
      return (Ok => True, Value => R);
   end Divisor_Count;

   function Divisor_Sigma (K : U32; N : U64) return Count_Result is
      F                : Factor_List;
      Count            : Natural;
      R                : U128 := 1;
      Power, Term, Sum : U128;
   begin
      if N = 0 then
         return Fail_Bad_N;
      end if;
      Factor (N, F, Count);
      for I in 1 .. Count loop
         --  Power := p**K, checked; K above 127 overflows for every prime.
         Power := 1;
         if K > 0 then
            if K > 127 then
               return Fail_Overflow;
            end if;
            for J in 1 .. K loop
               if Power > U128'Last / U128 (F (I).P) then
                  return Fail_Overflow;
               end if;
               Power := Power * U128 (F (I).P);
            end loop;
         end if;
         Term := 1;
         Sum := 1;
         for J in 1 .. F (I).E loop
            if Term > U128'Last / Power then
               return Fail_Overflow;
            end if;
            Term := Term * Power;
            if Sum > U128'Last - Term then
               return Fail_Overflow;
            end if;
            Sum := Sum + Term;
         end loop;
         if Sum > U128'Last / R then
            return Fail_Overflow;
         end if;
         R := R * Sum;
      end loop;
      return (Ok => True, Value => R);
   end Divisor_Sigma;

   function Omega (N : U64) return Count_Result is
      F     : Factor_List;
      Count : Natural;
   begin
      if N = 0 then
         return Fail_Bad_N;
      end if;
      Factor (N, F, Count);
      return (Ok => True, Value => U128 (Count));
   end Omega;

   function Big_Omega (N : U64) return Count_Result is
      F     : Factor_List;
      Count : Natural;
      R     : U128 := 0;
   begin
      if N = 0 then
         return Fail_Bad_N;
      end if;
      Factor (N, F, Count);
      for I in 1 .. Count loop
         R := R + U128 (F (I).E);
      end loop;
      return (Ok => True, Value => R);
   end Big_Omega;

end Ricemath_Sequences.Arithmetic;
