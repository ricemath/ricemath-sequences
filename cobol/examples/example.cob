*> Example of cobol/README.md: Fibonacci, totient and an error status.
IDENTIFICATION DIVISION.
PROGRAM-ID. EXAMPLE.
DATA DIVISION.
WORKING-STORAGE SECTION.
COPY RMSEQDET.
01 N32                     USAGE BINARY-LONG UNSIGNED.
01 N64                     USAGE BINARY-DOUBLE UNSIGNED.
01 RESULT-U64              USAGE BINARY-DOUBLE UNSIGNED.
01 RC                      USAGE BINARY-LONG.
01 KIND                    USAGE BINARY-LONG.
PROCEDURE DIVISION.
MAIN.
    MOVE 50 TO N32
    CALL "rm_sequences_fibonacci" USING BY VALUE N32
        BY REFERENCE RESULT-U64 RM-DETAIL RETURNING RC
    DISPLAY "fibonacci(50) status " RC " value " RESULT-U64
    MOVE 36 TO N64
    CALL "rm_sequences_totient" USING BY VALUE N64
        BY REFERENCE RESULT-U64 RM-DETAIL RETURNING RC
    DISPLAY "totient(36) status " RC " value " RESULT-U64
    MOVE 0 TO N64
    CALL "rm_sequences_totient" USING BY VALUE N64
        BY REFERENCE RESULT-U64 RM-DETAIL RETURNING RC
    CALL "rm_sequences_error_kind" USING BY VALUE RC RETURNING KIND
    DISPLAY "totient(0) status " RC " kind " KIND " field "
        FUNCTION TRIM(RM-D-FIELD)
    STOP RUN.
