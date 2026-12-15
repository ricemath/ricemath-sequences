with Ada.Exceptions;
with Ada.Strings.Fixed;
with AUnit.Assertions; use AUnit.Assertions;
with Ricemath_Sequences;
with Ricemath_Sequences.Integer_Text;
with Ada.Containers; use type Ada.Containers.Count_Type;
with Fixtures; use Fixtures;
package body Fixture_Tests is
   procedure Reject_Text (Source : String; Line : String) is
   begin
      declare
         Unused : constant Table := Read_Text (Source);
      begin
         Assert (Unused.Is_Empty and then False, "accepted bad fixture");
      end;
   exception
      when E : Fixture_Error =>
         Assert (Ada.Strings.Fixed.Index
           (Ada.Exceptions.Exception_Message (E), "line " & Line) > 0, "line diagnostic");
   end Reject_Text;
   procedure Reader (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Rust : constant Table := Read ("tests/fixtures/values.tsv");
      Go : constant Table := Read ("go/testdata/fixtures/values.tsv");
      Empty : constant Table := Read_Text (Header & ASCII.LF);
   begin
      --  Given both fixture files, reading preserves every row and empty field.
      Assert (Rust.Length = Go.Length and then Rust.Length = 2698, "Go row count");
      Assert (Empty.Is_Empty, "header only");
      for I in Rust.First_Index .. Rust.Last_Index loop
         Assert (Rust (I).Fields = Go (I).Fields, "Go row contents");
      end loop;
      declare
         Sample : constant Table := Read_Text
           ("# comment" & ASCII.LF & Header & ASCII.CR & ASCII.LF &
            "sample" & ASCII.HT & ASCII.HT & "-" & ASCII.HT & "[]" & ASCII.HT);
      begin
         Assert (Sample.Length = 1, "unterminated last line");
         Assert (Field (Sample.First_Element, 2) = "", "empty argument");
         Assert (Field (Sample.First_Element, 5) = "", "empty last field");
         Assert (Sample.First_Element.Line = 3, "physical line");
      end;
      Reject_Text (Header & ASCII.LF & "bad", "2");
      Reject_Text ("# comment" & ASCII.LF, "2");
      Reject_Text ("bad", "1");
      Reject_Text (Header & ASCII.LF & "sample" & ASCII.HT & "[bad]" &
        ASCII.HT & "-" & ASCII.HT & "[]" & ASCII.HT & "-", "2");
      Reject_Text (Header & ASCII.LF & "sample" & ASCII.HT & "[]]" &
        ASCII.HT & "-" & ASCII.HT & "[]" & ASCII.HT & "-", "2");
      Reject_Text (Header & ASCII.LF & "sample" & ASCII.HT & "[[]]" &
        ASCII.HT & "-" & ASCII.HT & "[]" & ASCII.HT & "-", "2");
   end Reader;
   procedure Replay (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Data : constant Table := Read ("tests/fixtures/values.tsv");
      Wrong : Boolean := False;
      Wrong_Name : Boolean := False;
      function Echo (C : Fixture_Case) return Outcome is
      begin
         if Wrong_Name then
            return (Ok => False, Failure => Ricemath_Sequences.Invalid ("wrong", ""));
         elsif Wrong then
            return (Ok => True, Value => Text ("wrong"));
         elsif Field (C, 3) /= "-" then
            return (Ok => False, Failure => Error_From (Field (C, 3)));
         elsif Above_Limit (Field (C, 4), U64_Max) then
            return (Ok => False, Failure => Ricemath_Sequences.Overflow_Error ("test"));
         end if;
         return (Ok => True, Value => C.Fields (4));
      end Echo;
      function Run is new Replay_Rows (Echo);
      procedure Reject (Rows : Table; Name : String) is
         Unused : Report;
      begin
         Unused := Run (Rows, Name, U64_Max);
         Assert (Unused.Rows = 0 and then False, "accepted wrong replay");
      exception
         when Fixture_Error => null;
      end Reject;
      R : Report;
   begin
      Assert (Ricemath_Sequences.Integer_Text.Above_Limit
        (U128_Max, U64_Max), "library u64 type overflow");
      Assert (Above_Limit (U128_Max, U64_Max), "u64 type overflow");
      Assert (not Above_Limit (U64_Max, U64_Max), "u64 boundary");
      Assert (not Above_Limit ("none;true;[]", U64_Max), "nonnumeric outputs");
      --  Given each function, replay checks O, X, errors and u64 overflow exactly.
      for C of Data loop
         R := Run (Data, Field (C, 1), U64_Max);
         Assert (R.Rows > 0, "no replay rows");
      end loop;
      declare
         Rows : Table;
         C : Fixture_Case := Data.First_Element;
      begin
         C.Fields (5) := Text ("wrong route X");
         Rows.Append (C);
         Reject (Rows, Field (C, 1));
         Reject (Rows, "absent function");
         Rows.Clear;
         for Error_Case of Data loop
            if Ada.Strings.Fixed.Index (Field (Error_Case, 3), "InvalidInput:") = 1 then
               Rows.Append (Error_Case);
               exit;
            end if;
         end loop;
         Wrong_Name := True;
         Reject (Rows, Field (Rows.First_Element, 1));
         Wrong_Name := False;
      end;
      Wrong := True;
      Reject (Data, "fibonacci");
   end Replay;
end Fixture_Tests;
