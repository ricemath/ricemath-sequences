with Ada.Containers.Indefinite_Vectors;
with Ada.Strings.Fixed;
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
           (Want (I) = Got (I),
            What & " differs at line" & I'Image & ": page has """ & Got (I)
            & """ but expected """ & Want (I) & """");
      end loop;
      Assert (Want.Length = Got.Length, What & " has another number of lines");
   end Compare;

   type Name_List is array (Positive range <>) of access constant String;

   function N (Text : String) return access constant String
   is (new String'(Text));

   Names : constant Name_List :=
     [N ("Fibonacci"), N ("Lucas"), N ("Fibonacci_Into"), N ("Fibonacci_Index"),
      N ("Binomial"), N ("Catalan"), N ("Bell"), N ("Stirling2"), N ("Stirling1"),
      N ("Factorial"), N ("Double_Factorial"), N ("Subfactorial"), N ("Polygonal"),
      N ("Pyramidal"), N ("Polygonal_Index"), N ("Partitions_Into"),
      N ("Distinct_Partitions_Into"), N ("Is_Prime"), N ("Next_Prime"),
      N ("Prev_Prime"), N ("Primes_Into"), N ("Nth_Prime"), N ("Binomial_Transform"),
      N ("Inverse_Binomial_Transform"), N ("Mobius_Transform"),
      N ("Inverse_Mobius_Transform"), N ("Euler_Transform"),
      N ("Inverse_Euler_Transform"), N ("Berlekamp_Massey"),
      N ("Guess_Linear_Recurrence"), N ("Linear_Recurrence_Nth"),
      N ("Linear_Recurrence_Nth_Mod")];

   procedure Functions_Documented (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Lines : constant Vector := Read (Page);
      Parts : constant array (1 .. 4) of access constant String :=
        [N ("**Ada call:**"), N ("**Units:**"), N ("**It fails when:**"),
         N ("**Example:**")];
   begin
      for Name of Names loop
         declare
            Start : Natural := 0;
         begin
            for I in 1 .. Natural (Lines.Length) loop
               if Lines (I) = "### " & Name.all then
                  Start := I;
               end if;
            end loop;
            Assert (Start > 0, "docs/ada.md has no section for " & Name.all);
            for Part of Parts loop
               declare
                  Found : Boolean := False;
                  I     : Natural := Start + 1;
               begin
                  while I <= Natural (Lines.Length)
                    and then not Starts (Lines (I), "#")
                  loop
                     Found := Found or else Starts (Lines (I), Part.all);
                     I := I + 1;
                  end loop;
                  Assert (Found, Name.all & " has no " & Part.all & " line");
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
