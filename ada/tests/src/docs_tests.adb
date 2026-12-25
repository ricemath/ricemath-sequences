with Ada.Characters.Handling;
with Ada.Containers.Indefinite_Vectors;
with Ada.Directories;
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
      "Big_Omega Mobius Is_Prime_U128 Factor Factor_U128 Radical Abc_Quality ";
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

   --  The C header lists each function. Each one needs an Ada function in ada/src, or an
   --  entry here with its reason.
   Header : constant String := "capi/include/ricemath_sequences.h";

   function Is_Exception (Name : String) return Boolean
   is (Name in "error_kind" | "error_kind_name"   --  Ada gives an Error record, not a code.
       | "motzkin_u128" | "schroeder_large_u128"   --  Count_Result is u128 already.
       | "schroeder_small_u128" | "zigzag_u128"
       --  Later task: the Ada binding of the factor and wide-prime functions.
       | "is_prime_u128" | "factor" | "factor_u128" | "radical" | "abc_quality");

   --  The Ada name of a C name: words in Title_Case, joined by underscores.
   function Ada_Name (Name : String) return String is
      Result : String := Name;
      Upper  : Boolean := True;
   begin
      for I in Result'Range loop
         if Result (I) = '_' then
            Upper := True;
         elsif Upper then
            Result (I) := Ada.Characters.Handling.To_Upper (Result (I));
            Upper := False;
         end if;
      end loop;
      return Result;
   end Ada_Name;

   function Declared (Name : String) return Boolean is
      Search : Ada.Directories.Search_Type;
      Item   : Ada.Directories.Directory_Entry_Type;
      Found  : Boolean := False;
   begin
      Ada.Directories.Start_Search (Search, "ada/src", "*.ads");
      while not Found and then Ada.Directories.More_Entries (Search) loop
         Ada.Directories.Get_Next_Entry (Search, Item);
         for Line of Read (Ada.Directories.Full_Name (Item)) loop
            for Kind of Split ("function procedure ") loop
               Found := Found or else Starts (Line, "   " & Kind & " " & Name & " ")
                 or else Line = "   " & Kind & " " & Name;
            end loop;
         end loop;
      end loop;
      Ada.Directories.End_Search (Search);
      return Found;
   end Declared;

   procedure Header_Covered (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Marker : constant String := "rm_sequences_";
      Count  : Natural := 0;
   begin
      for Line of Read (Header) loop
         declare
            Start : constant Natural := Ada.Strings.Fixed.Index (Line, Marker);
            Stop  : constant Natural := Ada.Strings.Fixed.Index (Line, "(");
         begin
            if Starts (Line, "int32_t ") and then Start > 0 and then Stop > Start then
               declare
                  Name : constant String := Line (Start + Marker'Length .. Stop - 1);
               begin
                  Count := Count + 1;
                  if not Is_Exception (Name) then
                     Assert (Declared (Ada_Name (Name)),
                             "The C function " & Name & " has no Ada function "
                             & Ada_Name (Name));
                  end if;
               end;
            end if;
         end;
      end loop;
      Assert (Count >= 40, "The header lists" & Count'Image & " functions");
   end Header_Covered;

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
