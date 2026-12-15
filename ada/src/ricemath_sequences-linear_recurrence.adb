with Ricemath_Sequences.Euler_Transform;

package body Ricemath_Sequences.Linear_Recurrence
  with SPARK_Mode => Off
is

   use type Ricemath_Sequences.Euler_Transform.I128;

   Step_Text : constant String :=
     "a product or a partial sum does not fit i128";

   function Add_Mod (A, B, P : U64) return U64
   is (U64 ((U128 (A) + U128 (B)) mod U128 (P)));

   --  One new term from the ring buffer; the sum runs over ascending j.
   function Checked_Step
     (Coeffs : I128_Array;
      Window : I128_Array;
      Start  : Natural;
      Total  : out I128) return Boolean
   is
      Order   : constant Natural := Coeffs'Length;
      Product : I128;
   begin
      Total := 0;
      for J in 0 .. Order - 1 loop
         if not Mul
                  (Coeffs (Coeffs'First + J),
                   Window (Window'First + (Start + Order - (J + 1)) mod Order),
                   Product)
           or else not Add (Total, Product, Total)
         then
            return False;
         end if;
      end loop;
      return True;
   end Checked_Step;

   function Linear_Recurrence_Nth
     (Coeffs : I128_Array;
      Init   : I128_Array;
      N      : U64;
      Work   : in out I128_Array) return Term_Result
   is
      Order : constant Natural := Coeffs'Length;
      Start : Natural := 0;
      Next  : I128;
   begin
      if Order = 0 then
         return (Ok => False, Failure => Invalid ("coeffs", "empty"));
      elsif Init'Length /= Order then
         return
           (Ok      => False,
            Failure =>
              Invalid ("init", "length differs from the coefficients"));
      elsif Work'Length < Order then
         return (Ok => False, Failure => Invalid ("work", "buffer too short"));
      end if;
      if N < U64 (Order) then
         return (Ok => True, Value => Init (Init'First + Natural (N)));
      end if;
      for I in 0 .. Order - 1 loop
         Work (Work'First + I) := Init (Init'First + I);
      end loop;
      for K in U64 (Order) .. N loop
         if not Checked_Step
                  (Coeffs,
                   Work (Work'First .. Work'First + Order - 1),
                   Start,
                   Next)
         then
            return (Ok => False, Failure => Overflow_Error (Step_Text));
         end if;
         Work (Work'First + Start) := Next;
         Start := (if Start + 1 = Order then 0 else Start + 1);
      end loop;
      return
        (Ok    => True,
         Value =>
           Work (Work'First + (if Start = 0 then Order - 1 else Start - 1)));
   end Linear_Recurrence_Nth;

   procedure Mul_Reduce
     (Work              : in out U64_Array;
      Coeffs            : U64_Array;
      P                 : U64;
      Left, Right, Dest : Natural)
   is
      Order : constant Natural := Coeffs'Length;
      Prod  : constant Natural := Work'First + 2 * Order;
      Base  : constant Natural := Work'First;
      T     : U64;
   begin
      for Offset in 0 .. 2 * Order - 1 loop
         Work (Prod + Offset) := 0;
      end loop;
      for I in 0 .. Order - 1 loop
         for J in 0 .. Order - 1 loop
            Work (Prod + I + J) :=
              Add_Mod
                (Work (Prod + I + J),
                 Mul_Mod (Work (Base + Left + I), Work (Base + Right + J), P),
                 P);
         end loop;
      end loop;
      if Order > 1 then
         for Degree in reverse Order .. 2 * Order - 2 loop
            T := Work (Prod + Degree);
            if T /= 0 then
               for J in 0 .. Order - 1 loop
                  Work (Prod + Degree - (J + 1)) :=
                    Add_Mod
                      (Work (Prod + Degree - (J + 1)),
                       Mul_Mod (T, Coeffs (Coeffs'First + J), P),
                       P);
               end loop;
            end if;
         end loop;
      end if;
      for Offset in 0 .. Order - 1 loop
         Work (Base + Dest + Offset) := Work (Prod + Offset);
      end loop;
   end Mul_Reduce;

   function Linear_Recurrence_Nth_Mod
     (Coeffs : U64_Array;
      Init   : U64_Array;
      N      : U64;
      P      : U64;
      Work   : in out U64_Array) return Mod_Result
   is
      Order    : constant Natural := Coeffs'Length;
      Exponent : U64 := N;
      Total    : U64 := 0;
   begin
      if P < 2 then
         return (Ok => False, Failure => Invalid ("p", "below 2"));
      elsif Order = 0 or else (for some C of Coeffs => C >= P) then
         return
           (Ok      => False,
            Failure => Invalid ("coeffs", "empty or not below the modulus"));
      elsif Init'Length /= Order or else (for some V of Init => V >= P) then
         return
           (Ok      => False,
            Failure =>
              Invalid
                ("init",
                 "length differs from the coefficients or not below the modulus"));
      elsif Work'Length < 4 * Order then
         return (Ok => False, Failure => Invalid ("work", "buffer too short"));
      end if;
      for I in 0 .. 2 * Order - 1 loop
         Work (Work'First + I) := 0;
      end loop;
      Work (Work'First) := 1;
      if Order = 1 then
         Work (Work'First + 1) := Coeffs (Coeffs'First);
      else
         Work (Work'First + Order + 1) := 1;
      end if;
      while Exponent > 0 loop
         if Exponent mod 2 = 1 then
            Mul_Reduce (Work, Coeffs, P, 0, Order, 0);
         end if;
         Mul_Reduce (Work, Coeffs, P, Order, Order, Order);
         Exponent := Exponent / 2;
      end loop;
      for I in 0 .. Order - 1 loop
         Total :=
           Add_Mod
             (Total,
              Mul_Mod (Work (Work'First + I), Init (Init'First + I), P),
              P);
      end loop;
      return (Ok => True, Value => Total);
   end Linear_Recurrence_Nth_Mod;

end Ricemath_Sequences.Linear_Recurrence;
