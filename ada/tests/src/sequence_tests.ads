with AUnit.Test_Cases;
--  Replay of the Berlekamp-Massey and combinatorial rows, and ports of the Rust unit tests.
package Sequence_Tests is
   procedure Replay (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Unit_Ports (T : in out AUnit.Test_Cases.Test_Case'Class);
end Sequence_Tests;
