--  Factors of an integer, a prime test to 128 bits, the radical and the abc quality.
--  The same five functions and the same results as module factor of the Rust crate.

with Ricemath_Sequences.Integers; use Ricemath_Sequences.Integers;

package Ricemath_Sequences.Factorization
  with SPARK_Mode => Off  --  128-bit modular steps and a rho walk; not proved.
is

   type Prime_Test is (Composite, Prime, Probable_Prime);
   --  Probable_Prime: the Baillie-PSW test passed; no proof (only above 2**64).

   type Prime_Power_64 is record
      Prime    : U64 := 0;
      Exponent : Natural := 0;
   end record;

   type Prime_Power_64_Array is
     array (Positive range <>) of Prime_Power_64;

   type Prime_Power_128 is record
      Prime    : U128 := 0;
      Exponent : Natural := 0;
   end record;

   type Prime_Power_128_Array is
     array (Positive range <>) of Prime_Power_128;

   type Factor_Result (Ok : Boolean := False) is record
      case Ok is
         when True =>
            Count : Natural := 0;

         when False =>
            Failure : Error;
      end case;
   end record;
   --  Count is the number of pairs written to the output.

   type Factor_128_Result (Ok : Boolean := False) is record
      case Ok is
         when True =>
            Count : Natural := 0;
            Rest  : U128 := 1;

         when False =>
            Failure : Error;
      end case;
   end record;
   --  Rest is the part of N that is not split (1 when complete).

   type Radical_Result (Ok : Boolean := False) is record
      case Ok is
         when True =>
            Value : U64 := 1;

         when False =>
            Failure : Error;
      end case;
   end record;

   function Is_Prime_U128 (N : U128) return Prime_Test;
   --  Formula: exact below 2**64; above, Composite is exact and Probable_Prime
   --  is the Baillie-PSW answer. Dimensionless; no errors.

   function Factor
     (N : U64; Output : in out Prime_Power_64_Array) return Factor_Result;
   --  Formula: the prime factors of N with exponents, ascending; 15 entries are
   --  always enough; Factor (1) gives 0 pairs. Dimensionless.
   --  Errors: Invalid_Input "n" for N = 0; Invalid_Input "out" when Output is short.

   function Factor_U128
     (N         : U128;
      Max_Steps : U64;
      Output    : in out Prime_Power_128_Array) return Factor_128_Result;
   --  Formula: the prime factors found within Max_Steps steps of the rho method;
   --  26 entries are always enough. Dimensionless.
   --  Errors: Invalid_Input "n" for N = 0; Invalid_Input "out" when Output is short.

   function Radical (N : U64) return Radical_Result;
   --  Formula: the product of the different primes of N. Dimensionless.
   --  Errors: Invalid_Input "n" for N = 0.

   function Abc_Quality (A, B, C : U64) return Long_Float_Results.Result;
   --  Formula: ln C / (ln rad A + ln rad B + ln rad C). Dimensionless.
   --  Errors, in order: Invalid_Input "a" or "b" for 0; Overflow when A + B does
   --  not fit u64; Invalid_Input "c" when C /= A + B; Invalid_Input "b" when
   --  gcd (A, B) > 1.

end Ricemath_Sequences.Factorization;
