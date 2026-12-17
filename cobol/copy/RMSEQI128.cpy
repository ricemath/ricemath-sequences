*> A C __int128 as two 64-bit halves, low half first (little-endian).
*> Copy these two lines under a table entry, for example
*>     05 RM-ENTRY OCCURS 8 TIMES.
*>         COPY RMSEQI128.
    10 RM-LO              USAGE BINARY-DOUBLE UNSIGNED.
    10 RM-HI              USAGE BINARY-DOUBLE SIGNED.
