*> A C unsigned __int128 as two 64-bit halves, low half first (little-endian).
*> Use it for the work table and the result of the named numbers, for example
*>     05 RM-WORK OCCURS 300 TIMES.
*>         COPY RMSEQU128.
    10 RM-ULO             USAGE BINARY-DOUBLE UNSIGNED.
    10 RM-UHI             USAGE BINARY-DOUBLE UNSIGNED.
