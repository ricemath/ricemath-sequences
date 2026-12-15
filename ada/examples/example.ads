--  The example of docs/ada.md. Run writes each output line through Put.

package Example is

   type Line_Writer is access procedure (Line : String);

   procedure Run (Put : not null Line_Writer);

end Example;
