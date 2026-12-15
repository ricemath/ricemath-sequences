with Ada.Strings;
with Ada.Strings.Fixed;
with Ricemath_Sequences;               use Ricemath_Sequences;
with Ricemath_Sequences.Combinatorial; use Ricemath_Sequences.Combinatorial;
with Ricemath_Sequences.Elementary;
with Ricemath_Sequences.Integers;      use Ricemath_Sequences.Integers;
with Ricemath_Sequences.Primes;

package body Example is

   function Image (Value : U128) return String
   is (Ada.Strings.Fixed.Trim (U128'Image (Value), Ada.Strings.Left));

   procedure Run (Put : not null Line_Writer) is
      Ways  : constant Count_Result := Binomial (12, 5);
      Prime : constant Primes.Prime_Result := Primes.Next_Prime (100);
      Big   : constant Count_Result := Elementary.Factorial (35);
   begin
      if Ways.Ok then
         Put ("binomial (12, 5) = " & Image (Ways.Value));
      end if;
      if Prime.Ok then
         Put
           ("next prime after 100 = "
            & Ada.Strings.Fixed.Trim (U64'Image (Prime.Value), Ada.Strings.Left));
      end if;
      if not Big.Ok then
         Put ("factorial (35) fails");
         Put (Message (Big.Failure));
      end if;
   end Run;

end Example;
