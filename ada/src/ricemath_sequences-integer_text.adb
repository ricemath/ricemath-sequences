package body Ricemath_Sequences.Integer_Text
  with SPARK_Mode => On
is
   function Above_Limit (Output, Limit : String) return Boolean is
      First : Integer := Output'First;
      function Exceeds (Token : String) return Boolean
      with Pre => Token'Last < Integer'Last
      is
         Start : Integer := Token'First;
      begin
         while Start <= Token'Last and then Token (Start) = '-' loop
            pragma Loop_Invariant (Start in Token'First .. Token'Last + 1);
            pragma Loop_Variant (Decreases => Token'Last - Start);
            Start := Start + 1;
         end loop;
         if Start > Token'Last then
            return False;
         end if;
         for C of Token (Start .. Token'Last) loop
            if C not in '0' .. '9' then
               return False;
            end if;
         end loop;
         while Start < Token'Last and then Token (Start) = '0' loop
            pragma Loop_Invariant (Start in Token'Range);
            pragma Loop_Variant (Decreases => Token'Last - Start);
            Start := Start + 1;
         end loop;
         declare
            N : constant String := Token (Start .. Token'Last);
         begin
            return
              N'Length > Limit'Length
              or else (N'Length = Limit'Length and then N > Limit)
              or else N'Length > U128_Max'Length
              or else (N'Length = U128_Max'Length and then N > U128_Max);
         end;
      end Exceeds;
   begin
      for I in Output'Range loop
         pragma Loop_Invariant (First in Output'First .. I);
         if Output (I) in ';' | ',' | '[' | ']' then
            if Exceeds (Output (First .. I - 1)) then
               return True;
            end if;
            First := I + 1;
         end if;
      end loop;
      return Exceeds (Output (First .. Output'Last));
   end Above_Limit;
end Ricemath_Sequences.Integer_Text;
