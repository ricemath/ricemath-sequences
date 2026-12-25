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
         return (Ok => False, Failure => No_Value_Error ("no prime below n"));
      end if;
      loop
         Candidate := Candidate - 1;
         if Is_Prime (Candidate) then
            return (Ok => True, Value => Candidate);
         end if;
      end loop;
   end Prev_Prime;

   --  The walk: 2, then the odd primes from a segmented sieve of Eratosthenes.
   --  Each segment holds 16,384 odd candidates; base flags cover odd divisors
   --  through 8193 and larger divisors use Is_Prime.
   Segment_Len : constant := 16_384;
   Base_Len    : constant := 4_096;

   type Flags is array (Natural range <>) of Boolean;

   type Sieve is record
      Base     : Flags (0 .. Base_Len - 1) := [others => True];
      Segment  : Flags (0 .. Segment_Len - 1) := [others => False];
      Low      : U64 := 3;
      Next_Low : U64 := 3;
      More     : Boolean := True;
      Cursor   : Natural := Segment_Len;
   end record;

   procedure Init (S : in out Sieve) is
      P : Natural;
      J : Natural;
   begin
      for I in 0 .. Base_Len - 1 loop
         P := 2 * I + 3;
         exit when P * P > 2 * Base_Len + 1;
         if S.Base (I) then
            J := (P * P - 3) / 2;
            while J < Base_Len loop
               S.Base (J) := False;
               J := J + P;
            end loop;
         end if;
      end loop;
   end Init;

   procedure Strike (S : in out Sieve; P, High : U64) is
      Square    : constant U64 := P * P;
      Remainder : constant U64 := S.Low mod P;
      Distance  : constant U64 := (if Remainder = 0 then 0 else P - Remainder);
      First     : U64;
      Index     : U64;
   begin
      if S.Low > U64'Last - Distance then
         return;
      end if;
      First := S.Low + Distance;
      if First < Square then
         First := Square;
      end if;
      if First mod 2 = 0 then
         if First > U64'Last - P then
            return;
         end if;
         First := First + P;
      end if;
      if First > High then
         return;
      end if;
      Index := (First - S.Low) / 2;
      while Index < Segment_Len loop
         S.Segment (Natural (Index)) := False;
         Index := Index + P;
      end loop;
   end Strike;

   function Refill (S : in out Sieve) return Boolean is
      High   : U64;
      Length : Natural;
      P      : U64 := 3;
   begin
      if not S.More then
         return False;
      end if;
      S.Low := S.Next_Low;
      High := (if S.Low > U64'Last - 32_766 then U64'Last else S.Low + 32_766);
      S.More := High <= U64'Last - 2;
      S.Next_Low := High + 2;
      Length := Natural ((High - S.Low) / 2) + 1;
      for I in S.Segment'Range loop
         S.Segment (I) := I < Length;
      end loop;
      while P <= High / P loop
         if (if (P - 3) / 2 < Base_Len
             then S.Base (Natural ((P - 3) / 2))
             else Is_Prime (P))
         then
            Strike (S, P, High);
         end if;
         P := P + 2;
      end loop;
      S.Cursor := 0;
      return True;
   end Refill;

   function Next (S : in out Sieve; Value : out U64) return Boolean is
      Index : Natural;
   begin
      Value := 0;
      loop
         if S.Cursor = Segment_Len and then not Refill (S) then
            return False;
         end if;
         Index := S.Cursor;
         S.Cursor := S.Cursor + 1;
         if S.Segment (Index) then
            Value := S.Low + 2 * U64 (Index);
            return True;
         end if;
      end loop;
   end Next;

   --  Next_In_Walk moves Candidate to the next prime; False at the end of u64.
   function Next_In_Walk
     (S : in out Sieve; Candidate : in out U64) return Boolean is
   begin
      if Candidate = 0 then
         Candidate := 2;
         return True;
      end if;
      return Next (S, Candidate);
   end Next_In_Walk;

   procedure Primes_Into (Output : in out U64_Array) is
      Candidate : U64 := 0;
      S         : Sieve;
   begin
      Init (S);
      for Slot of Output loop
         exit when not Next_In_Walk (S, Candidate);
         Slot := Candidate;
      end loop;
   end Primes_Into;

   function Nth_Prime (N : U32) return Prime_Result is
      Candidate : U64 := 0;
      S         : Sieve;
   begin
      if N = 0 then
         return
           (Ok => False, Failure => Invalid ("n", "prime indices start at 1"));
      end if;
      Init (S);
      for K in 1 .. N loop
         if not Next_In_Walk (S, Candidate) then
            return
              (Ok      => False,
               Failure =>
                 Overflow_Error ("the requested prime does not fit u64"));
         end if;
      end loop;
      return (Ok => True, Value => Candidate);
   end Nth_Prime;

   function Prime_Count_Work_Len (X : U64) return U64
   is (2 * (Isqrt (X) + 1));

   function Prime_Count (X : U64; Work : in out U64_Array) return Prime_Result
   is
      R     : U64;
      Width : Positive;
   begin
      if X < 2 then
         return (Ok => True, Value => 0);
      end if;
      R := Isqrt (X);
      Width := Positive (R) + 1;
      if Work'Length < 2 * Width then
         return
           (Ok      => False,
            Failure =>
              Invalid ("work", "work needs Prime_Count_Work_Len (x) entries"));
      end if;
      declare
         --  Lo (V) = Work (Base + V) = S (V); Hi (I) = Work (Base + Width + I) = S (X / I).
         Base : constant Integer := Work'First;
         Lo   : constant Integer := Base;
         Hi   : constant Integer := Base + Width;
      begin
         for V in 0 .. R loop
            Work (Lo + Integer (V)) := (if V = 0 then 0 else V - 1);
         end loop;
         Work (Hi) := 0;
         for I in 1 .. R loop
            Work (Hi + Integer (I)) := X / I - 1;
         end loop;
         for P in 2 .. R loop
            declare
               Sp : constant U64 := Work (Lo + Integer (P) - 1);
            begin
               if Work (Lo + Integer (P)) /= Sp then
                  for I in 1 .. U64'Min (R, X / (P * P)) loop
                     declare
                        Ip    : constant U64 := I * P;
                        Below : constant U64 :=
                          (if Ip <= R
                           then Work (Hi + Integer (Ip))
                           else Work (Lo + Integer (X / Ip)));
                     begin
                        Work (Hi + Integer (I)) :=
                          Work (Hi + Integer (I)) - (Below - Sp);
                     end;
                  end loop;
                  for V in reverse P * P .. R loop
                     Work (Lo + Integer (V)) :=
                       Work (Lo + Integer (V))
                       - (Work (Lo + Integer (V / P)) - Sp);
                  end loop;
               end if;
            end;
         end loop;
         return (Ok => True, Value => Work (Hi + 1));
      end;
   end Prime_Count;

end Ricemath_Sequences.Primes;
