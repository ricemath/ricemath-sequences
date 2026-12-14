package body Ricemath_Sequences
  with SPARK_Mode => On
is

   function Pad (Text : String) return String
   with
     Pre  => Text'Length <= Max_Text,
     Post => Pad'Result'Length = Max_Text and then Pad'Result'First = 1;

   function Pad (Text : String) return String is
      Result : String (1 .. Max_Text) := [others => ' '];
   begin
      Result (1 .. Text'Length) := Text;
      return Result;
   end Pad;

   function Invalid (Name, Reason : String) return Error is
     (Kind        => Invalid_Input,
      Reason      => Pad (Reason),
      Reason_Last => Reason'Length,
      Name        => Pad (Name),
      Name_Last   => Name'Length);

   function Overflow_Error (Reason : String) return Error is
     (Kind        => Overflow,
      Reason      => Pad (Reason),
      Reason_Last => Reason'Length);

   function No_Value_Error (Reason : String) return Error is
     (Kind        => No_Value,
      Reason      => Pad (Reason),
      Reason_Last => Reason'Length);

   function Message (E : Error) return String is
      Why : constant String := E.Reason (1 .. E.Reason_Last);
   begin
      case E.Kind is
         when Invalid_Input =>
            return "invalid input " & E.Name (1 .. E.Name_Last) & ": " & Why;

         when Overflow =>
            return "overflow: " & Why;

         when No_Value =>
            return "no value: " & Why;
      end case;
   end Message;

   package body Results
     with SPARK_Mode => Off  --  Float arithmetic: the unit is not proved.
   is
      function Success (Value : Real) return Result is
        (Ok => True, Value => Value);

      function Failed (Failure : Error) return Result is
        (Ok => False, Failure => Failure);
   end Results;

end Ricemath_Sequences;
