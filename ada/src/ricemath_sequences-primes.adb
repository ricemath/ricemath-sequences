package body Ricemath_Sequences.Primes
  with SPARK_Mode => Off  --  Same reason as the spec.
is

   use type U32;

   function Is_Prime (N : U64) return Boolean
   is (Ricemath_Sequences.Integers.Is_Prime (N));

   function Next_Prime (N : U64) return Prime_Result is
      Candidate : U64 := N;
   begin
      loop
         if Candidate = U64'Last then
            return
              (Ok      => False,
               Failure => Overflow_Error ("no greater prime fits u64"));
         end if;
         Candidate := Candidate + 1;
         if Is_Prime (Candidate) then
            return (Ok => True, Value => Candidate);
         end if;
      end loop;
   end Next_Prime;

   function Prev_Prime (N : U64) return Prime_Result is
      Candidate : U64 := N;
   begin
      if N <= 2 then
         return
           (Ok => False, Failure => No_Value_Error ("no prime below n"));
      end if;
      loop
         Candidate := Candidate - 1;
         if Is_Prime (Candidate) then
            return (Ok => True, Value => Candidate);
         end if;
      end loop;
   end Prev_Prime;

   --  The walk: 2, then the odd numbers 3, 5, 7, ... that are prime.
   --  Next_In_Walk moves Candidate to the next prime; False at the end of u64.
   function Next_In_Walk (Candidate : in out U64) return Boolean is
   begin
      if Candidate = 0 then
         Candidate := 2;
         return True;
      end if;
      loop
         if Candidate >= U64'Last - 1 then
            return False;
         end if;
         Candidate := (if Candidate = 2 then 3 else Candidate + 2);
         if Is_Prime (Candidate) then
            return True;
         end if;
      end loop;
   end Next_In_Walk;

   procedure Primes_Into (Output : in out U64_Array) is
      Candidate : U64 := 0;
   begin
      for Slot of Output loop
         exit when not Next_In_Walk (Candidate);
         Slot := Candidate;
      end loop;
   end Primes_Into;

   function Nth_Prime (N : U32) return Prime_Result is
      Candidate : U64 := 0;
   begin
      if N = 0 then
         return
           (Ok      => False,
            Failure => Invalid ("n", "prime indices start at 1"));
      end if;
      for K in 1 .. N loop
         if not Next_In_Walk (Candidate) then
            return
              (Ok      => False,
               Failure =>
                 Overflow_Error ("the requested prime does not fit u64"));
         end if;
      end loop;
      return (Ok => True, Value => Candidate);
   end Nth_Prime;

end Ricemath_Sequences.Primes;
