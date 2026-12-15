with Ada.Text_IO;
with Example;

procedure Example_Main is

   procedure Put_Line (Line : String) is
   begin
      Ada.Text_IO.Put_Line (Line);
   end Put_Line;

begin
   Example.Run (Put_Line'Unrestricted_Access);
end Example_Main;
