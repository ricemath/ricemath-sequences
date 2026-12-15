with Ricemath_Sequences.Integers; use Ricemath_Sequences.Integers;

package body Ricemath_Sequences.Checked_I128
  with SPARK_Mode => Off
is

   use type Ricemath_Sequences.Euler_Transform.I128;

   Half : constant U128 := 2**127;

   function Magnitude (A : I128) return U128
   is (if A >= 0 then U128 (A) else U128 (-(A + 1)) + 1);

   function Mul (A, B : I128; Product : out I128) return Boolean is
      Negative : constant Boolean := (A < 0) /= (B < 0);
      Limit    : constant U128 := (if Negative then Half else Half - 1);
      MA       : constant U128 := Magnitude (A);
      MB       : constant U128 := Magnitude (B);
   begin
      Product := 0;
      if MA = 0 or else MB = 0 then
         return True;
      end if;
      if MA > Limit / MB then
         return False;
      end if;
      declare
         M : constant U128 := MA * MB;
      begin
         if Negative then
            Product := (if M = Half then I128'First else -I128 (M));
         else
            Product := I128 (M);
         end if;
      end;
      return True;
   end Mul;

   function Add (A, B : I128; Sum : out I128) return Boolean is
   begin
      Sum := 0;
      if (B > 0 and then A > I128'Last - B)
        or else (B < 0 and then A < I128'First - B)
      then
         return False;
      end if;
      Sum := A + B;
      return True;
   end Add;

end Ricemath_Sequences.Checked_I128;
