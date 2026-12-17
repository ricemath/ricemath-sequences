with Ricemath_Sequences.Checked_I128;

package body Ricemath_Sequences.Transform
  with SPARK_Mode => Off  --  Same reason as the spec.
is

   use type Ricemath_Sequences.Euler_Transform.I128;

   Binomial_Max : constant := 128;

   function Overflowed return Status
   is (Ok      => False,
       Failure =>
         Overflow_Error ("a term or a partial sum does not fit i128"));

   function Mobius_Mu (M : U128) return Integer is
      Rest   : U128 := M;
      Factor : U128 := 2;
      Sign   : Integer := 1;
   begin
      while Factor <= Rest loop
         --  Factor * Factor > Rest, without a product that can leave u128.
         exit when Factor > Rest / Factor;
         if Rest mod Factor = 0 then
            Rest := Rest / Factor;
            if Rest mod Factor = 0 then
               return 0;
            end if;
            Sign := -Sign;
         end if;
         Factor := Factor + 1;
      end loop;
      return (if Rest > 1 then -Sign else Sign);
   end Mobius_Mu;

   function Gcd_U128 (A, B : U128) return U128 is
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
   end Gcd_U128;

   --  C (n, k + 1) = C (n, k) * (n - k) / (k + 1), exact in u128. The common
   --  factor of Coeff and Denom goes first, so no product leaves u128 when
   --  the result fits. False when the result does not fit.
   function Next_Binomial
     (Coeff : U128; N, K : Natural; Result : out U128) return Boolean
   is
      Numer : constant U128 := U128 (N - K);
      Denom : constant U128 := U128 (K + 1);
      G1    : constant U128 := Gcd_U128 (Coeff, Denom);
      C     : constant U128 := Coeff / G1;
      D     : constant U128 := Denom / G1;
      --  D is coprime to C, and the result is an integer, so D divides Numer.
      Q     : constant U128 := Numer / D;
   begin
      Result := 0;
      if Q /= 0 and then C > U128'Last / Q then
         return False;
      end if;
      Result := C * Q;
      return True;
   end Next_Binomial;

   function Add_Term
     (Sum : in out I128; Coeff : U128; Value : I128; Negate : Boolean)
      return Boolean
   is
      Term : I128;
   begin
      if Coeff > U128 (I128'Last)
        or else not Checked_I128.Mul (I128 (Coeff), Value, Term)
      then
         return False;
      end if;
      if Negate then
         if Term = I128'First then
            return False;
         end if;
         Term := -Term;
      end if;
      return Checked_I128.Add (Sum, Term, Sum);
   end Add_Term;

   function Write_Binomial
     (A : I128_Array; Output : in out I128_Array; Negate_Odd : Boolean)
      return Status
   is
      Sum   : I128;
      Coeff : U128;
   begin
      if A'Length > Binomial_Max then
         return (Ok => False, Failure => Invalid ("a", "more than 128 terms"));
      elsif Output'Length < A'Length then
         return (Ok => False, Failure => Invalid ("out", "buffer too short"));
      end if;
      for N in 0 .. A'Length - 1 loop
         Sum := 0;
         Coeff := 1;
         for K in 0 .. N loop
            if not Add_Term
                     (Sum,
                      Coeff,
                      A (K + 1),
                      Negate_Odd and then (N - K) mod 2 = 1)
            then
               return Overflowed;
            end if;
            if K < N and then not Next_Binomial (Coeff, N, K, Coeff) then
               return Overflowed;
            end if;
         end loop;
         Output (N + 1) := Sum;
      end loop;
      return (Ok => True);
   end Write_Binomial;

   --  Sum over the divisors d of n, ascending; Inverse selects the plain sum.
   function Write_Over_Divisors
     (A : I128_Array; Output : in out I128_Array; Inverse : Boolean)
      return Status
   is
      Sum  : I128;
      Sign : Integer;
      Term : I128;
   begin
      if Output'Length < A'Length then
         return (Ok => False, Failure => Invalid ("out", "buffer too short"));
      end if;
      for N in 1 .. A'Length loop
         Sum := 0;
         for D in 1 .. N loop
            if N mod D = 0 then
               Sign := (if Inverse then 1 else Mobius_Mu (U128 (N / D)));
               Term := A (D);
               if Sign < 0 then
                  if Term = I128'First then
                     return Overflowed;
                  end if;
                  Term := -Term;
               end if;
               if Sign /= 0 and then not Checked_I128.Add (Sum, Term, Sum) then
                  return Overflowed;
               end if;
            end if;
         end loop;
         Output (N) := Sum;
      end loop;
      return (Ok => True);
   end Write_Over_Divisors;

   function Binomial_Transform
     (A : I128_Array; Output : in out I128_Array) return Status
   is (Write_Binomial (A, Output, False));

   function Inverse_Binomial_Transform
     (A : I128_Array; Output : in out I128_Array) return Status
   is (Write_Binomial (A, Output, True));

   function Mobius_Transform
     (A : I128_Array; Output : in out I128_Array) return Status
   is (Write_Over_Divisors (A, Output, False));

   function Inverse_Mobius_Transform
     (A : I128_Array; Output : in out I128_Array) return Status
   is (Write_Over_Divisors (A, Output, True));

end Ricemath_Sequences.Transform;
