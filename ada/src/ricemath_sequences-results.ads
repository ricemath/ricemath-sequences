--  The result of a function that makes a real value: a value or an error.

generic
   type Real is digits <>;
package Ricemath_Sequences.Results
  with SPARK_Mode => Off  --  Float arithmetic: the unit is not proved.
is

   type Result (Ok : Boolean := False) is record
      case Ok is
         when True =>
            Value : Real := 0.0;

         when False =>
            Failure : Error;
      end case;
   end record;

   function Success (Value : Real) return Result;

   function Failed (Failure : Error) return Result;

end Ricemath_Sequences.Results;
