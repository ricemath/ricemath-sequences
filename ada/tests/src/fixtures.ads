with Ada.Containers.Vectors;
with Ada.Strings.Unbounded;
with Ricemath_Sequences;
with Ricemath_Sequences.Integer_Text;
--  Exact integer fixtures. There are no floating values or tolerance columns.
package Fixtures is
   use Ada.Strings.Unbounded;
   function Text (S : String) return Unbounded_String renames To_Unbounded_String;
   Header : constant String := "function" & ASCII.HT & "args" & ASCII.HT &
     "error" & ASCII.HT & "o" & ASCII.HT & "x";
   U64_Max : constant String := "18446744073709551615";
   U128_Max : constant String := "340282366920938463463374607431768211455";
   type Field_Array is array (Positive range 1 .. 5) of Unbounded_String;
   type Fixture_Case is record
      Fields : Field_Array;
      Line : Positive;
   end record;
   package Tables is new Ada.Containers.Vectors (Positive, Fixture_Case);
   subtype Table is Tables.Vector;
   Fixture_Error : exception;
   function Field (C : Fixture_Case; Index : Positive) return String;
   function Read_Text (Source : String) return Table;
   function Read (Path : String) return Table;
   function Above_Limit (Output, Limit : String) return Boolean
     renames Ricemath_Sequences.Integer_Text.Above_Limit;
   function Error_From (Token : String) return Ricemath_Sequences.Error;
   type Outcome (Ok : Boolean := False) is record
      case Ok is
         when True => Value : Unbounded_String;
         when False => Failure : Ricemath_Sequences.Error;
      end case;
   end record;
   type Report is record
      Rows, Error_Rows, Type_Overflow_Rows, X_Rows : Natural := 0;
   end record;
   generic
      with function Evaluate (C : Fixture_Case) return Outcome;
   function Replay_Rows
     (Data : Table; Name : String; Limit : String := U128_Max) return Report;
end Fixtures;
