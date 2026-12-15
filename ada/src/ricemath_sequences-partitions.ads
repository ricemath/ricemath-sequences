--  The partition numbers p (n) and the numbers q (n) of partitions into
--  distinct parts, as prefixes. The unit is generic over the output type, so
--  the same code serves U64 and U128 like the Uint trait of src/partitions.rs.

generic
   type T is mod <>;
   type T_Array is array (Positive range <>) of T;
package Ricemath_Sequences.Partitions with
    SPARK_Mode => Off  --  Generic modular loops; not proved in this row.
is

   type Status (Ok : Boolean := True) is record
      case Ok is
         when True =>
            null;

         when False =>
            Failure : Error;
      end case;
   end record;

   function Partitions_Into (Output : in out T_Array) return Status;
   --  Formula: Output (n + 1) = p (n), the product of 1 / (1 - x**k).
   --  Dimensionless counts. An empty Output succeeds.
   --  Errors: Overflow when a term does not fit T (Output is then unspecified).

   function Distinct_Partitions_Into (Output : in out T_Array) return Status;
   --  Formula: Output (n + 1) = q (n), the product of (1 + x**k).
   --  Dimensionless counts. An empty Output succeeds.
   --  Errors: Overflow when a term does not fit T (Output is then unspecified).

end Ricemath_Sequences.Partitions;
