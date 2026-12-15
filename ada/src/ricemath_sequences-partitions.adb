package body Ricemath_Sequences.Partitions
  with SPARK_Mode => Off  --  Same reason as the spec.
is

   Wide : constant Boolean := T'Modulus = 2**128;
   --  A u128 sum that wraps is "partition sum"; a narrower sum is "partition term".

   procedure Initialize (Output : in out T_Array) is
   begin
      Output := [others => 0];
      if Output'Length > 0 then
         Output (Output'First) := 1;
      end if;
   end Initialize;

   --  Output (I) := Output (I) + Output (I - K), checked. Callers give K <= I.
   function Add_Term
     (Output : in out T_Array; I, K : Natural) return Boolean
   is
      Previous : constant T := Output (Output'First + I - K);
      Sum      : constant T := Output (Output'First + I) + Previous;
   begin
      if Sum < Previous then
         return False;
      end if;
      Output (Output'First + I) := Sum;
      return True;
   end Add_Term;

   function Overflowed return Status
   is (Ok      => False,
       Failure =>
         Overflow_Error (if Wide then "partition sum" else "partition term"));

   function Partitions_Into (Output : in out T_Array) return Status is
   begin
      Initialize (Output);
      for K in 1 .. Output'Length - 1 loop
         for I in K .. Output'Length - 1 loop
            if not Add_Term (Output, I, K) then
               return Overflowed;
            end if;
         end loop;
      end loop;
      return (Ok => True);
   end Partitions_Into;

   function Distinct_Partitions_Into (Output : in out T_Array) return Status
   is
   begin
      Initialize (Output);
      for K in 1 .. Output'Length - 1 loop
         for I in reverse K .. Output'Length - 1 loop
            if not Add_Term (Output, I, K) then
               return Overflowed;
            end if;
         end loop;
      end loop;
      return (Ok => True);
   end Distinct_Partitions_Into;

end Ricemath_Sequences.Partitions;
