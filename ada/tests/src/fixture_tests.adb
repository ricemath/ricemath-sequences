with Ada.Exceptions;
with Ada.Strings.Fixed;
with AUnit.Assertions; use AUnit.Assertions;
with Ricemath_Sequences;
with Ada.Containers; use type Ada.Containers.Count_Type;
with Fixtures; use Fixtures;
package body Fixture_Tests is
   procedure Reader (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Rust : constant Table := Read ("tests/fixtures/values.tsv");
      Go : constant Table := Read ("go/testdata/fixtures/values.tsv");
      Empty : constant Table := Read_Text (Header & ASCII.LF);
   begin
      --  Given both fixture files, reading preserves every row and empty field.
      Assert (Rust.Length = Go.Length and then Rust.Length > 0, "Go row count");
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
      for Bad of [1 => "bad", 2 => Header & ASCII.LF & "bad",
                  3 => "# comment" & ASCII.LF] loop
         begin
            declare
               Unused : constant Table := Read_Text (Bad);
            begin
               Assert (Unused.Is_Empty and then False, "accepted bad row");
            end;
         exception
            when E : Fixture_Error =>
               Assert (Ada.Strings.Fixed.Index
                 (Ada.Exceptions.Exception_Message (E), "line") > 0, "line diagnostic");
         end;
      end loop;
   end Reader;

   procedure Replay (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Data : constant Table := Read ("tests/fixtures/values.tsv");
      Wrong : Boolean := False;
      function Echo (C : Fixture_Case) return Outcome is
      begin
         if Wrong then
            return (Ok => True, Value => Text ("wrong"));
         elsif Field (C, 3) /= "-" then
            return (Ok => False, Failure => Error_From (Field (C, 3)));
         elsif Above_Limit (Field (C, 4), U64_Max) then
            return (Ok => False, Failure => Ricemath_Sequences.Overflow_Error ("test"));
         end if;
         return (Ok => True, Value => C.Fields (4));
      end Echo;
      function Run is new Replay_Rows (Echo);
      R : Report;
   begin
      --  Given each function, replay checks O, X, errors and u64 overflow exactly.
      for C of Data loop
         R := Run (Data, Field (C, 1), U64_Max);
         Assert (R.Rows > 0, "no replay rows");
      end loop;
      Wrong := True;
      begin
         R := Run (Data, "fibonacci", U64_Max);
         Assert (False, "accepted wrong result");
      exception
         when Fixture_Error => null;
      end;
   end Replay;
end Fixture_Tests;
