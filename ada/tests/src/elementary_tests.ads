with AUnit.Test_Cases;
--  Replay of the elementary, Euler transform and Fibonacci rows, and ports of
--  the Rust unit tests. The rows are exact integers: no f32 or f64 bound.
package Elementary_Tests is
   procedure Replay (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Unit_Ports (T : in out AUnit.Test_Cases.Test_Case'Class);
end Elementary_Tests;
