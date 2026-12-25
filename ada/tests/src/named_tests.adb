with Ada.Strings.Fixed;
with Ada.Text_IO;
with AUnit.Assertions; use AUnit.Assertions;
with Ricemath_Sequences; use Ricemath_Sequences;
with Ricemath_Sequences.Combinatorial;
with Ricemath_Sequences.Integers; use Ricemath_Sequences.Integers;
with Ricemath_Sequences.Named_Numbers; use Ricemath_Sequences.Named_Numbers;
with Ricemath_Sequences.Primes;
--  The rows are exact integers: there is no tolerance.
package body Named_Tests is

   use type Ricemath_Sequences.Combinatorial.U32;



   function Trim (S : String) return String
   is (Ada.Strings.Fixed.Trim (S, Ada.Strings.Both));

   --  Text of V, or "big" when V has more than 38 digits (above u128).
   function Fits (S : String; Limit : String) return Boolean
   is (S'Length < Limit'Length or else (S'Length = Limit'Length and then S <= Limit));

   U128_Text : constant String := "340282366920938463463374607431768211455";
   I127_Text : constant String := "170141183460469231731687303715884105727";

   procedure Replay (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      File : Ada.Text_IO.File_Type;
      Work : U128_Array (1 .. 400) := [others => 0];
      Rows : Natural := 0;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, "tests/generated/named_numbers.tsv");
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (File);
         begin
            if Line'Length > 0 and then Line (Line'First) /= '#'
              and then Line (Line'First .. Line'First + 7) /= "function"
            then
               declare
                  T1   : constant Natural := Ada.Strings.Fixed.Index (Line, "" & ASCII.HT);
                  T2   : constant Natural :=
                    Ada.Strings.Fixed.Index (Line, "" & ASCII.HT, T1 + 1);
                  Name : constant String := Line (Line'First .. T1 - 1);
                  Idx  : constant String := Line (T1 + 1 .. T2 - 1);
                  Want : constant String := Line (T2 + 1 .. Line'Last);
                  N    : constant U32 := (if Idx'Length <= 9 then U32'Value (Idx) else 0);

                  procedure Check_Count (R : Count_Result) is
                  begin
                     if Fits (Want, U128_Text) then
                        Assert (R.Ok and then Trim (R.Value'Image) = Want,
                                Name & " " & Idx & " differs");
                     else
                        Assert (not R.Ok and then R.Failure.Kind = Overflow,
                                Name & " " & Idx & " should overflow");
                     end if;
                  end Check_Count;
               begin
                  Rows := Rows + 1;
                  if Name = "motzkin" then
                     Check_Count (Motzkin (N));
                  elsif Name = "schroeder_large" then
                     Check_Count (Schroeder_Large (N));
                  elsif Name = "schroeder_small" then
                     Check_Count (Schroeder_Small (N));
                  elsif Name = "zigzag" then
                     Check_Count (Zigzag (N, Work));
                  elsif Name = "zigzag_work_len" then
                     Assert (Trim (Zigzag_Work_Len (N)'Image) = Want, "zigzag_work_len " & Idx);
                  elsif Name = "prime_count_work_len" then
                     Assert (Trim (Primes.Prime_Count_Work_Len (U64'Value (Idx))'Image) = Want,
                             "prime_count_work_len " & Idx);
                  elsif Name = "prime_count" then
                     declare
                        X : constant U64 := U64'Value (Idx);
                        W : U64_Array (1 .. Positive (Primes.Prime_Count_Work_Len (X))) :=
                          [others => 0];
                        R : constant Primes.Prime_Result := Primes.Prime_Count (X, W);
                     begin
                        Assert (R.Ok and then Trim (R.Value'Image) = Want, "prime_count " & Idx);
                     end;
                  elsif Name = "genocchi" then
                     declare
                        R     : constant Signed_Result := Genocchi (N, Work);
                        Mag   : constant String := (if Want (Want'First) = '-' then Want (Want'First + 1 .. Want'Last) else Want);
                     begin
                        if N > 38 and then not R.Ok then
                           Assert (R.Failure.Kind = Overflow, "G " & Idx);
                        else
                           Assert (Fits (Mag, I127_Text) and then R.Ok
                                   and then Trim (R.Value'Image) = Want, "G " & Idx);
                        end if;
                     end;
                  elsif Name = "bernoulli" then
                     declare
                        R : constant Fraction_Result := Bernoulli (N, Work);
                        Slash : constant Natural := Ada.Strings.Fixed.Index (Want, "/");
                     begin
                        if N > 38 and then not R.Ok then
                           Assert (R.Failure.Kind = Overflow, "B " & Idx);
                        else
                           Assert (R.Ok
                                   and then Trim (R.Numerator'Image) & "/" & Trim (R.Denominator'Image) = Want,
                                   "B " & Idx & " differs" & Slash'Image);
                        end if;
                     end;
                  else
                     Assert (False, "unknown function " & Name);
                  end if;
               end;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      Assert (Rows > 800, "row count");
   end Replay;

   procedure Invalid_Input (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Short  : U128_Array (1 .. 3) := [others => 0];
      Short2 : U64_Array (1 .. 3) := [others => 0];
      Z      : constant Count_Result := Zigzag (5, Short);
      P      : constant Primes.Prime_Result := Primes.Prime_Count (100, Short2);
   begin
      Assert (not Z.Ok and then Z.Failure.Kind = Invalid_Input
              and then Z.Failure.Name (1 .. Z.Failure.Name_Last) = "work", "zigzag work");
      Assert (not Bernoulli (16, Short).Ok and then not Genocchi (8, Short).Ok, "short work");
      Assert (not P.Ok and then P.Failure.Name (1 .. P.Failure.Name_Last) = "work", "count work");
      Assert (Primes.Prime_Count (1, Short2).Ok, "x = 1 needs no work");
   end Invalid_Input;

end Named_Tests;
