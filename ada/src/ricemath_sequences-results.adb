package body Ricemath_Sequences.Results
  with SPARK_Mode => Off  --  Float arithmetic: the unit is not proved.
is

   function Success (Value : Real) return Result is
     (Ok => True, Value => Value);

   function Failed (Failure : Error) return Result is
     (Ok => False, Failure => Failure);

end Ricemath_Sequences.Results;
