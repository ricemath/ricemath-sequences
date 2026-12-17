*> struct RmSequencesErrorDetail of ricemath_sequences.h (176 bytes).
*> Pass it BY REFERENCE, or BY VALUE a null POINTER when no detail is wanted.
 01 RM-DETAIL.
    05 RM-D-CODE            USAGE BINARY-LONG.
    05 RM-D-SET             USAGE BINARY-LONG UNSIGNED.
    05 RM-D-EXPECTED        USAGE BINARY-DOUBLE UNSIGNED.
    05 RM-D-FOUND           USAGE BINARY-DOUBLE UNSIGNED.
    05 RM-D-INDEX           USAGE BINARY-DOUBLE UNSIGNED.
    05 RM-D-EXPECTED-VALUE  USAGE COMP-2.
    05 RM-D-FOUND-VALUE     USAGE COMP-2.
    05 RM-D-FIELD           PIC X(32).
    05 RM-D-REASON          PIC X(128).
