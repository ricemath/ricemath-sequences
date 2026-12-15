with Ada.Text_IO;
package body Fixtures is
   function Field (C : Fixture_Case; Index : Positive) return String is
     (To_String (C.Fields (Index)));

   procedure Bad (Line : Positive; Reason : String) is
   begin
      raise Fixture_Error with "fixture line" & Line'Image & ": " & Reason;
   end Bad;

   procedure Check_Lists (Args : String; Line : Positive) is
            Start_Item : Integer := Args'First;
            In_List : Boolean := False;
   begin
            for I in Args'Range loop
               if Args (I) = '[' then
                  In_List := True;
                  Start_Item := I + 1;
               elsif In_List and then Args (I) in ',' | ']' then
                  if I > Start_Item or else Args (I) = ',' then
                     declare
                        N : constant Long_Long_Long_Integer :=
                          Long_Long_Long_Integer'Value (Args (Start_Item .. I - 1));
                        pragma Unreferenced (N);
                     begin
                        for J in Start_Item .. I - 1 loop
                           if Args (J) not in '0' .. '9' and then
                             not (J = Start_Item and then Args (J) = '-')
                           then
                              Bad (Line, "bad decimal list item");
                           end if;
                        end loop;
                     exception
                        when Constraint_Error => Bad (Line, "bad i128 list item");
                     end;
                  elsif I > Args'First and then Args (I - 1) = ',' then
                     Bad (Line, "empty list item");
                  end if;
                  In_List := Args (I) /= ']';
                  Start_Item := I + 1;
               end if;
            end loop;
            if In_List then
               Bad (Line, "unclosed list");
            end if;
   end Check_Lists;

   function Read_Text (Source : String) return Table is
      Result : Table;
      Start : Integer := Source'First;
      Line : Positive := 1;
      Have_Header : Boolean := False;
      procedure Accept_Line (S : String) is
         C : Fixture_Case := (Fields => [others => Null_Unbounded_String], Line => Line);
         First : Integer := S'First;
         Column : Positive := 1;
      begin
         if S'Length > 0 and then S (S'First) = '#' then
            return;
         elsif not Have_Header then
            if S /= Header then
               Bad (Line, "expected function, args, error, o, x columns");
            end if;
            Have_Header := True;
            return;
         end if;
         for I in S'Range loop
            if S (I) = ASCII.HT then
               if Column = 5 then
                  Bad (Line, "too many fields");
               end if;
               C.Fields (Column) := Text (S (First .. I - 1));
               First := I + 1;
               Column := Column + 1;
            end if;
         end loop;
         if Column /= 5 then
            Bad (Line, "expected five fields");
         end if;
         C.Fields (5) := Text (S (First .. S'Last));
         Check_Lists (Field (C, 2), Line);
         Result.Append (C);
      end Accept_Line;
      procedure Take_Line (Last : Integer) is
         Finish : Integer := Last;
      begin
         if Finish >= Start and then Source (Finish) = ASCII.CR then
            Finish := Finish - 1;
         end if;
         Accept_Line (Source (Start .. Finish));
      end Take_Line;
   begin
      for I in Source'Range loop
         if Source (I) = ASCII.LF then
            Take_Line (I - 1);
            Start := I + 1;
            Line := Line + 1;
         end if;
      end loop;
      if Start <= Source'Last then
         Take_Line (Source'Last);
      end if;
      if not Have_Header then
         Bad (Line, "no header");
      end if;
      return Result;
   end Read_Text;

   function Read (Path : String) return Table is
      File : Ada.Text_IO.File_Type;
      Source : Unbounded_String;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
      while not Ada.Text_IO.End_Of_File (File) loop
         Append (Source, Ada.Text_IO.Get_Line (File) & ASCII.LF);
      end loop;
      Ada.Text_IO.Close (File);
      return Read_Text (To_String (Source));
   exception
      when others =>
         if Ada.Text_IO.Is_Open (File) then
            Ada.Text_IO.Close (File);
         end if;
         raise;
   end Read;

   function Above_Limit (Output, Limit : String) return Boolean is
      First : Integer := Output'First;
      function Exceeds (Token : String) return Boolean is
         Start : Integer := Token'First;
      begin
         while Start <= Token'Last and then Token (Start) = '-' loop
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
            Start := Start + 1;
         end loop;
         declare
            N : constant String := Token (Start .. Token'Last);
         begin
            return N'Length > Limit'Length or else
              (N'Length = Limit'Length and then N > Limit) or else
              N'Length > U128_Max'Length or else
              (N'Length = U128_Max'Length and then N > U128_Max);
         end;
      end Exceeds;
   begin
      for I in Output'Range loop
         if Output (I) in ';' | ',' | '[' | ']' then
            if Exceeds (Output (First .. I - 1)) then
               return True;
            end if;
            First := I + 1;
         end if;
      end loop;
      return Exceeds (Output (First .. Output'Last));
   end Above_Limit;

   function Error_From (Token : String) return Ricemath_Sequences.Error is
      use Ricemath_Sequences;
      Prefix : constant String := "InvalidInput:";
   begin
      if Token = "Overflow" then
         return Overflow_Error ("");
      elsif Token = "NoValue" then
         return No_Value_Error ("");
      elsif Token'Length > Prefix'Length and then
        Token (Token'First .. Token'First + Prefix'Length - 1) = Prefix
      then
         return Invalid (Token (Token'First + Prefix'Length .. Token'Last), "");
      end if;
      raise Fixture_Error with "unknown error token " & Token;
   end Error_From;

   function Replay_Rows
     (Data : Table; Name : String; Limit : String := U128_Max) return Report
   is
      R : Report;
      Failures : Unbounded_String;
      use Ricemath_Sequences;
      function Matches (Token : String; Got : Outcome) return Boolean is
         Want : constant Error := Error_From (Token);
      begin
         return not Got.Ok and then Want.Kind = Got.Failure.Kind and then
           (Want.Kind /= Invalid_Input or else
            Want.Name (1 .. Want.Name_Last) = Got.Failure.Name (1 .. Got.Failure.Name_Last));
      end Matches;
   begin
      for C of Data loop
         if Field (C, 1) = Name then
            R.Rows := R.Rows + 1;
            declare
               Got : constant Outcome := Evaluate (C);
               Good : Boolean;
            begin
               if Field (C, 3) /= "-" then
                  R.Error_Rows := R.Error_Rows + 1;
                  Good := Matches (Field (C, 3), Got);
               elsif Above_Limit (Field (C, 4), Limit) then
                  R.Type_Overflow_Rows := R.Type_Overflow_Rows + 1;
                  Good := Matches ("Overflow", Got);
               else
                  Good := Got.Ok and then To_String (Got.Value) = Field (C, 4);
                  if Got.Ok and then Field (C, 5) /= "-" then
                     R.X_Rows := R.X_Rows + 1;
                     Good := Good and then To_String (Got.Value) = Field (C, 5);
                  end if;
               end if;
               if not Good then
                  Append (Failures, " line" & C.Line'Image);
               end if;
            end;
         end if;
      end loop;
      if R.Rows = 0 or else Length (Failures) > 0 then
         raise Fixture_Error with "failed rows of " & Name & To_String (Failures);
      end if;
      return R;
   end Replay_Rows;
end Fixtures;
