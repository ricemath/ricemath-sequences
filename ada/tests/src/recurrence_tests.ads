with AUnit.Test_Cases;
--  Replay of the guess and linear recurrence rows, and ports of the Rust unit tests.
package Recurrence_Tests is
   procedure Replay (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Unit_Ports (T : in out AUnit.Test_Cases.Test_Case'Class);
end Recurrence_Tests;
