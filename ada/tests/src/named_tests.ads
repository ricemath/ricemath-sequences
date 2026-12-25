with AUnit.Test_Cases;
--  Replay of tests/generated/named_numbers.tsv, read in place, and one invalid input per function.
package Named_Tests is
   procedure Replay (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Invalid_Input (T : in out AUnit.Test_Cases.Test_Case'Class);
end Named_Tests;
