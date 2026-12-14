with AUnit.Reporter.Text;
with AUnit.Run;
with AUnit.Status;
with Ada.Command_Line;
with Ricemath_Tests;

procedure Test_Main is
   function Runner is new AUnit.Run.Test_Runner_With_Status (Ricemath_Tests.Suite);
   Reporter : AUnit.Reporter.Text.Text_Reporter;
begin
   if Runner (Reporter) /= AUnit.Status.Success then
      Ada.Command_Line.Set_Exit_Status (Ada.Command_Line.Failure);
   end if;
end Test_Main;
