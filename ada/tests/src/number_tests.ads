with AUnit.Test_Cases;

--  Fixture replay and ports of the Rust tests of partitions, primes and transform.
package Number_Tests is
   procedure Replay (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Unit_Ports (T : in out AUnit.Test_Cases.Test_Case'Class);
end Number_Tests;
