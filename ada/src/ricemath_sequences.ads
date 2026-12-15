--  The error type of the crate. An error is a value, not an exception.
--  It has the same three kinds and the same texts as Error in src/error.rs.

package Ricemath_Sequences
  with SPARK_Mode => On
is

   Version : constant String := "0.1.1";
   --  The same text as the version in Cargo.toml.

   Max_Text : constant := 96;
   --  The most characters of a name or of a reason.

   subtype Text_Length is Natural range 0 .. Max_Text;

   type Error_Kind is (Invalid_Input, Overflow, No_Value);

   type Error (Kind : Error_Kind := Overflow) is record
      Reason      : String (1 .. Max_Text) := [others => ' '];
      Reason_Last : Text_Length := 0;
      case Kind is
         when Invalid_Input =>
            Name      : String (1 .. Max_Text) := [others => ' '];
            Name_Last : Text_Length := 0;

         when Overflow | No_Value =>
            null;
      end case;
   end record;

   function Invalid (Name, Reason : String) return Error
   with Pre => Name'Length <= Max_Text and then Reason'Length <= Max_Text;
   --  Error.InvalidInput with the name and the reason.

   function Overflow_Error (Reason : String) return Error
   with Pre => Reason'Length <= Max_Text;
   --  Error.Overflow with the reason.

   function No_Value_Error (Reason : String) return Error
   with Pre => Reason'Length <= Max_Text;
   --  Error.NoValue with the reason.

   function Message (E : Error) return String;
   --  The Display text of the Rust error.

   generic
      type Real is digits <>;
   package Results with
       SPARK_Mode => Off  --  Float arithmetic: the unit is not proved.
   is
      --  The result of a function that makes a real value: a value or an error.

      type Result (Ok : Boolean := False) is record
         case Ok is
            when True =>
               Value : Real := 0.0;

            when False =>
               Failure : Error;
         end case;
      end record;

      function Success (Value : Real) return Result
      is (Ok => True, Value => Value);

      function Failed (Failure : Error) return Result
      is (Ok => False, Failure => Failure);
   end Results;

   package Float_Results is new Results (Real => Float);

   package Long_Float_Results is new Results (Real => Long_Float);

end Ricemath_Sequences;
