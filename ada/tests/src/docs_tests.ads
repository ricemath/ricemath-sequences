with AUnit.Test_Cases;

--  The checks of docs/ada.md, of the example and of ada/alire.toml.
--  The gate runs the tests from the repository root.
package Docs_Tests is
   procedure Functions_Documented (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Example_Equals_Document (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Header_Covered (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Alire_Fields (T : in out AUnit.Test_Cases.Test_Case'Class);
end Docs_Tests;
