with AUnit.Test_Cases;

--  Fixture replay and unit checks of totient, divisor and omega functions.
package Arithmetic_Tests is
   procedure Replay (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Unit_Checks (T : in out AUnit.Test_Cases.Test_Case'Class);
end Arithmetic_Tests;
