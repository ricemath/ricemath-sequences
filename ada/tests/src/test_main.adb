with Ada.Command_Line;
with Ada.Text_IO;
with AUnit;
with AUnit.Assertions;
with AUnit.Reporter.Text;
with AUnit.Run;
with AUnit.Test_Cases;
with AUnit.Test_Suites;
with Ricemath_Sequences;
with Fixture_Tests;
with Integer_Tests;
with Sequence_Tests;
with Named_Tests;
with Recurrence_Tests;
with Elementary_Tests;
with Number_Tests;
with Arithmetic_Tests;
with Factor_Tests;
with Docs_Tests;

--  One unit holds the suite and the main program, to keep the file count low.
procedure Test_Main is

   use AUnit.Assertions;
   use Ricemath_Sequences;

   type Case_Type is new AUnit.Test_Cases.Test_Case with null record;

   overriding
   function Name (T : Case_Type) return AUnit.Message_String
   is (AUnit.Format ("Ricemath_Sequences"));

   overriding
   procedure Register_Tests (T : in out Case_Type);

   --  The first version line of Cargo.toml. The gate runs from the repository root.
   function Cargo_Version return String is
      File : Ada.Text_IO.File_Type;
      Key  : constant String := "version = """;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, "Cargo.toml");
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (File);
         begin
            if Line'Length > Key'Length
              and then Line (Line'First .. Line'First + Key'Length - 1) = Key
            then
               Ada.Text_IO.Close (File);
               return Line (Line'First + Key'Length .. Line'Last - 1);
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      return "";
   end Cargo_Version;

   procedure Test_Version (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Assert (Version = Cargo_Version, "Version differs from Cargo.toml");
   end Test_Version;

   procedure Test_Texts (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Assert
        (Message (Invalid ("n", "must be positive")) = "invalid input n: must be positive",
         "invalid input text");
      Assert (Message (Overflow_Error ("u64")) = "overflow: u64", "overflow text");
      Assert (Message (No_Value_Error ("no prime below 2")) = "no value: no prime below 2",
              "no value text");
      Assert (Message (Invalid ("", "")) = "invalid input : ", "empty parts");
   end Test_Texts;

   procedure Test_Bounds (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Full : constant String (1 .. Max_Text) := [others => 'x'];
      Shifted : constant String (7 .. 9) := "why";
   begin
      Assert
        (Message (Invalid (Full, Full)) = "invalid input " & Full & ": " & Full,
         "maximum name and reason lengths");
      Assert (Message (Overflow_Error (Full)) = "overflow: " & Full, "maximum reason");
      Assert (Message (No_Value_Error (Shifted)) = "no value: why", "non-unit bounds");
      Assert (Message (Overflow_Error ("")) = "overflow: ", "empty overflow reason");
      Assert (Message (No_Value_Error ("")) = "no value: ", "empty no-value reason");
   end Test_Bounds;

   procedure Test_Kinds (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Assert (Invalid ("a", "b").Kind = Invalid_Input, "kind of invalid");
      Assert (Overflow_Error ("b").Kind = Overflow, "kind of overflow");
      Assert (No_Value_Error ("b").Kind = No_Value, "kind of no value");
   end Test_Kinds;

   procedure Test_Results (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      use Ricemath_Sequences.Float_Results;
      use Ricemath_Sequences.Long_Float_Results;
      F : constant Float_Results.Result := Float_Results.Success (1.5);
      L : constant Long_Float_Results.Result := Long_Float_Results.Success (2.5);
      FE : constant Float_Results.Result :=
        Float_Results.Failed (No_Value_Error ("x"));
      E : constant Long_Float_Results.Result :=
        Long_Float_Results.Failed (Overflow_Error ("x"));
   begin
      Assert (F.Ok and then F.Value = 1.5, "Float result");
      Assert (L.Ok and then L.Value = 2.5, "Long_Float result");
      Assert (not FE.Ok and then Message (FE.Failure) = "no value: x", "Float failure");
      Assert (not E.Ok and then Message (E.Failure) = "overflow: x", "failed result");
   end Test_Results;

   overriding
   procedure Register_Tests (T : in out Case_Type) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Integer_Tests.Helpers'Access, "Integer helpers");
      Register_Routine (T, Sequence_Tests.Replay'Access, "Berlekamp-Massey and combinatorial replay");
      Register_Routine (T, Sequence_Tests.Unit_Ports'Access, "Ports of the Rust unit tests");
      Register_Routine (T, Named_Tests.Replay'Access, "Named numbers and prime count replay");
      Register_Routine (T, Named_Tests.Invalid_Input'Access, "Named numbers invalid input");
      Register_Routine (T, Recurrence_Tests.Replay'Access, "Guess and linear recurrence replay");
      Register_Routine (T, Recurrence_Tests.Unit_Ports'Access, "Ports of the recurrence unit tests");
      Register_Routine (T, Number_Tests.Replay'Access, "Partitions, primes and transform replay");
      Register_Routine (T, Number_Tests.Unit_Ports'Access, "Ports of the partitions, primes and transform unit tests");
      Register_Routine (T, Arithmetic_Tests.Replay'Access, "Arithmetic replay");
      Register_Routine (T, Arithmetic_Tests.Unit_Checks'Access, "Arithmetic unit checks");
      Register_Routine (T, Factor_Tests.Unit_Checks'Access, "Factor and wide prime unit checks");
      Register_Routine (T, Elementary_Tests.Replay'Access, "Elementary, Euler and Fibonacci replay");
      Register_Routine (T, Elementary_Tests.Unit_Ports'Access, "Ports of the elementary unit tests");
      Register_Routine (T, Docs_Tests.Functions_Documented'Access, "Each function is in docs/ada.md");
      Register_Routine (T, Docs_Tests.Example_Equals_Document'Access, "Example equals docs/ada.md");
      Register_Routine (T, Docs_Tests.Header_Covered'Access, "Each function of the C header is in Ada");
      Register_Routine (T, Docs_Tests.Alire_Fields'Access, "Alire fields");
      Register_Routine (T, Fixture_Tests.Reader'Access, "Fixture reader");
      Register_Routine (T, Fixture_Tests.Replay'Access, "Exact fixture replay");
      Register_Routine (T, Test_Version'Unrestricted_Access, "Version equals Cargo.toml");
      Register_Routine (T, Test_Texts'Unrestricted_Access, "Error texts equal the Rust text");
      Register_Routine (T, Test_Bounds'Unrestricted_Access, "Error text bounds");
      Register_Routine (T, Test_Kinds'Unrestricted_Access, "Error kinds");
      Register_Routine (T, Test_Results'Unrestricted_Access, "Results for Float and Long_Float");
   end Register_Tests;

   --  The case lives as long as the main program, so the local access is safe.
   The_Case : aliased Case_Type;

   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      Test   : constant AUnit.Test_Cases.Test_Case_Access := The_Case'Unrestricted_Access;
      Result : constant AUnit.Test_Suites.Access_Test_Suite := new AUnit.Test_Suites.Test_Suite;
   begin
      Result.Add_Test (Test);
      return Result;
   end Suite;

   function Runner is new AUnit.Run.Test_Runner_With_Status (Suite);
   Reporter : AUnit.Reporter.Text.Text_Reporter;
begin
   if Runner (Reporter) in AUnit.Failure then
      Ada.Command_Line.Set_Exit_Status (Ada.Command_Line.Failure);
   end if;
end Test_Main;
