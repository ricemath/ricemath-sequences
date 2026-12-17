*> Status kinds of ricemath_sequences.h. A return code is the kind
*> plus 256 times the one-based position of the bad parameter.
 01 RM-KIND-CODES.
    05 RM-OK                PIC S9(9) COMP-5 VALUE 0.
    05 RM-INVALID-INPUT     PIC S9(9) COMP-5 VALUE 1.
    05 RM-OVERFLOW          PIC S9(9) COMP-5 VALUE 2.
    05 RM-NO-VALUE          PIC S9(9) COMP-5 VALUE 3.
    05 RM-NULL-POINTER      PIC S9(9) COMP-5 VALUE 4.
    05 RM-PANIC             PIC S9(9) COMP-5 VALUE 5.
    05 RM-UNKNOWN-ERROR     PIC S9(9) COMP-5 VALUE 6.
*> Bits of RM-D-SET in the error detail.
 01 RM-DETAIL-BITS.
    05 RM-DETAIL-EXPECTED       PIC S9(9) COMP-5 VALUE 1.
    05 RM-DETAIL-FOUND          PIC S9(9) COMP-5 VALUE 2.
    05 RM-DETAIL-INDEX          PIC S9(9) COMP-5 VALUE 4.
    05 RM-DETAIL-EXPECTED-VALUE PIC S9(9) COMP-5 VALUE 8.
    05 RM-DETAIL-FOUND-VALUE    PIC S9(9) COMP-5 VALUE 16.
