with Ada.Containers.Indefinite_Vectors;
with Ada.Strings.Fixed;
with Ada.Strings.Maps;
with Ada.Text_IO;
with AUnit.Assertions;
with Example;

package body Docs_Tests is

   use AUnit.Assertions;

   package Line_Vectors is new
     Ada.Containers.Indefinite_Vectors (Positive, String);
   use Line_Vectors;

   Page    : constant String := "docs/ada.md";
   Program : constant String := "ada/examples/example.adb";
   Alire   : constant String := "ada/alire.toml";

   function Read (Path : String) return Vector is
      File   : Ada.Text_IO.File_Type;
      Result : Vector;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
      while not Ada.Text_IO.End_Of_File (File) loop
         Result.Append (Ada.Text_IO.Get_Line (File));
      end loop;
      Ada.Text_IO.Close (File);
      return Result;
   end Read;

   function Starts (Line, Prefix : String) return Boolean
   is (Line'Length >= Prefix'Length
       and then Line (Line'First .. Line'First + Prefix'Length - 1) = Prefix);

   --  The lines of the first block that opens with Fence after the line Heading.
   function Block (Lines : Vector; Heading, Fence : String) return Vector is
      Result : Vector;
      Seen   : Boolean := False;
      Inside : Boolean := False;
   begin
      for Line of Lines loop
         if Inside then
            exit when Starts (Line, "```");
            Result.Append (Line);
         elsif Seen and then Line = Fence then
            Inside := True;
         elsif Line = Heading then
            Seen := True;
         end if;
      end loop;
      return Result;
   end Block;

   procedure Compare (What : String; Want, Got : Vector) is
   begin
      for I in 1 .. Natural'Min (Natural (Want.Length), Natural (Got.Length)) loop
         Assert
           (Want.Element (I) = Got.Element (I),
            What & " differs at line" & I'Image & ": page has """ & Got (I)
            & """ but expected """ & Want (I) & """");
      end loop;
      Assert (Natural (Want.Length) = Natural (Got.Length), What & " has another number of lines");
   end Compare;

   Names : constant String :=
      "Fibonacci Lucas Fibonacci_Into Fibonacci_Index Binomial Catalan Bell " &
      "Stirling2 Stirling1 Factorial Double_Factorial Subfactorial Polygonal " &
      "Pyramidal Polygonal_Index Partitions_Into Distinct_Partitions_Into " &
      "Is_Prime Next_Prime Prev_Prime Primes_Into Nth_Prime " &
      "Binomial_Transform Inverse_Binomial_Transform Mobius_Transform " &
      "Inverse_Mobius_Transform Euler_Transform Inverse_Euler_Transform " &
      "Berlekamp_Massey Guess_Linear_Recurrence Linear_Recurrence_Nth " &
      "Linear_Recurrence_Nth_Mod Totient Divisor_Count Divisor_Sigma Omega " &
      "Big_Omega ";
   --  The public functions of the Ada package, separated by spaces.

   function Split (Text : String) return Vector is
      Result : Vector;
      First  : Positive := Text'First;
   begin
      for I in Text'Range loop
         if Text (I) = ' ' then
            if I > First then
               Result.Append (Text (First .. I - 1));
            end if;
            First := I + 1;
         end if;
      end loop;
      return Result;
   end Split;

   procedure Functions_Documented (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Lines : constant Vector := Read (Page);
      Parts : constant Vector :=
        Split ("**Ada_call:** **Units:** **It_fails_when:** **Example:** ");
   begin
      for Name of Split (Names) loop
         declare
            Start : Natural := 0;
         begin
            for I in 1 .. Natural (Lines.Length) loop
               if Lines.Element (I) = "### " & Name then
                  Start := I;
               end if;
            end loop;
            Assert (Start > 0, "docs/ada.md has no section for " & Name);
            for Raw of Parts loop
               declare
                  Part  : constant String :=
                    Ada.Strings.Fixed.Translate
                      (Raw, Ada.Strings.Maps.To_Mapping ("_", " "));
                  Found : Boolean := False;
                  I     : Natural := Start + 1;
               begin
                  while I <= Natural (Lines.Length)
                    and then not Starts (Lines.Element (I), "#")
                  loop
                     Found := Found or else Starts (Lines.Element (I), Part);
                     I := I + 1;
                  end loop;
                  Assert (Found, Name & " has no " & Part & " line");
               end;
            end loop;
         end;
      end loop;
   end Functions_Documented;

   Output : Vector;

   procedure Collect (Line : String) is
   begin
      Output.Append (Line);
   end Collect;

   procedure Example_Equals_Document (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Lines : constant Vector := Read (Page);
   begin
      Compare ("The example code", Read (Program), Block (Lines, "## Example", "```ada"));
      Output.Clear;
      Example.Run (Collect'Unrestricted_Access);
      Compare ("The example output", Output, Block (Lines, "Output:", "```text"));
   end Example_Equals_Document;

   procedure Alire_Fields (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Lines : constant Vector := Read (Alire);

      function Value (Key : String) return String is
      begin
         for Line of Lines loop
            if Starts (Line, Key & " = ") then
               return Line (Line'First + Key'Length + 3 .. Line'Last);
            end if;
         end loop;
         Assert (False, "ada/alire.toml has no field " & Key);
         return "";
      end Value;

      Description : constant String := Value ("description");
   begin
      Assert (Description'Length <= 72 + 2, "The description has more than 72 characters");
      Assert (Starts (Value ("long-description"), """""""")
              and then Ada.Strings.Fixed.Index
                (Value ("long-description"), "https://ricemath.com/sequences") > 0,
              "The long description has no link");
      Assert (Value ("website") = """https://ricemath.com/sequences""", "website");
      Assert (Value ("authors") = "[""Kevin J. Rice""]", "authors");
      Assert (Value ("maintainers") = "[""Kevin J. Rice <info@ricemath.com>""]",
              "maintainers");
      Assert (Value ("maintainers-logins") = "[""justanyone""]", "maintainers-logins");
      Assert (Value ("licenses") /= "", "licenses");
      Assert (Value ("tags") /= "[]", "tags");
   end Alire_Fields;

end Docs_Tests;
