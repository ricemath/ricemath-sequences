package body Ricemath_Sequences.Euler_Transform
  with SPARK_Mode => Off  --  Same reason as the spec.
is

   Reason : constant String :=
     "Euler transform intermediate does not fit i128";

   function Overflowed return Status
   is (Ok => False, Failure => Overflow_Error (Reason));

   function Too_Short (Name : String) return Status
   is (Ok => False, Failure => Invalid (Name, "buffer too short"));

   function Mu (N : Positive) return Integer is
      M    : Natural := N;
      Sign : Integer := 1;
      P    : Natural := 2;
   begin
      while P <= M / P loop
         if M mod P = 0 then
            M := M / P;
            Sign := -Sign;
            if M mod P = 0 then
               return 0;
            end if;
         end if;
         P := P + 1;
      end loop;
      return (if M > 1 then -Sign else Sign);
   end Mu;

   function Euler_Transform
     (A : I128_Array; Output, Work : in out I128_Array) return Status
   is
      Sum : I128;
   begin
      if Output'Length < A'Length then
         return Too_Short ("out");
      elsif Work'Length < A'Length then
         return Too_Short ("work");
      end if;
      for K in 1 .. A'Length loop
         Sum := 0;
         for D in 1 .. K loop
            if K mod D = 0 then
               Sum := Sum + I128 (D) * A (D);
            end if;
         end loop;
         Work (K) := Sum;
      end loop;
      for N in 1 .. A'Length loop
         Sum := Work (N);
         for K in 1 .. N - 1 loop
            Sum := Sum + Work (K) * Output (N - K);
         end loop;
         Output (N) := Sum / I128 (N);
      end loop;
      return (Ok => True);
   exception
      when Constraint_Error =>
         return Overflowed;
   end Euler_Transform;

   function Inverse_Euler_Transform
     (B : I128_Array; Output, Work : in out I128_Array) return Status
   is
      Sum  : I128;
      Sign : Integer;
   begin
      if Output'Length < B'Length then
         return Too_Short ("out");
      elsif Work'Length < B'Length then
         return Too_Short ("work");
      end if;
      for N in 1 .. B'Length loop
         Sum := I128 (N) * B (N);
         for K in 1 .. N - 1 loop
            Sum := Sum - Work (K) * B (N - K);
         end loop;
         Work (N) := Sum;
      end loop;
      for N in 1 .. B'Length loop
         Sum := 0;
         for D in 1 .. N loop
            if N mod D = 0 then
               Sign := Mu (N / D);
               if Sign = -1 then
                  Sum := Sum + (-Work (D));
               elsif Sign = 1 then
                  Sum := Sum + Work (D);
               end if;
            end if;
         end loop;
         Output (N) := Sum / I128 (N);
      end loop;
      return (Ok => True);
   exception
      when Constraint_Error =>
         return Overflowed;
   end Inverse_Euler_Transform;

end Ricemath_Sequences.Euler_Transform;
