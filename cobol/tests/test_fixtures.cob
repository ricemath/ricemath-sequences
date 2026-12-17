*> Replays the scalar cases of tests/fixtures/values.tsv against the C library.
*> The path of the fixture file is the command line argument.
IDENTIFICATION DIVISION.
PROGRAM-ID. TESTFIX.
ENVIRONMENT DIVISION.
INPUT-OUTPUT SECTION.
FILE-CONTROL.
    SELECT FIXTURE ASSIGN TO DYNAMIC WS-PATH
        ORGANIZATION IS LINE SEQUENTIAL.
DATA DIVISION.
FILE SECTION.
FD FIXTURE.
01 FIX-LINE                PIC X(4096).
WORKING-STORAGE SECTION.
COPY RMSEQDET.
01 WS-PATH                 PIC X(512).
01 WS-EOF                  PIC 9 VALUE 0.
01 WS-FN                   PIC X(40).
01 WS-ARGS                 PIC X(400).
01 WS-ERR                  PIC X(60).
01 WS-O                    PIC X(400).
01 WS-X                    PIC X(400).
01 WS-A1-TXT               PIC X(100).
01 WS-A2-TXT               PIC X(100).
01 WS-TXT                  PIC X(400).
01 WS-I                    PIC 9(4).
01 WS-ACC                  PIC S9(38).
01 WS-NEG                  PIC 9.
01 WS-DIGIT                PIC 9.
01 WS-A1                   PIC S9(38).
01 WS-A2                   PIC S9(38).
01 WS-WANT                 PIC S9(38).
01 WS-GOT                  PIC S9(38).
01 WS-MAX64                PIC 9(20) VALUE 18446744073709551615.
01 WS-MAX32                PIC 9(10) VALUE 4294967295.
01 U64A                    USAGE BINARY-DOUBLE UNSIGNED.
01 U64B                    USAGE BINARY-DOUBLE UNSIGNED.
01 U32A                    USAGE BINARY-LONG UNSIGNED.
01 U32B                    USAGE BINARY-LONG UNSIGNED.
01 OUT-U64                 USAGE BINARY-DOUBLE UNSIGNED.
01 OUT-U32                 USAGE BINARY-LONG UNSIGNED.
01 OUT-I8                  USAGE BINARY-CHAR SIGNED.
01 OUT-I32                 USAGE BINARY-LONG.
01 RC                      USAGE BINARY-LONG.
01 KIND                    USAGE BINARY-LONG.
01 WS-KIND-WANT            USAGE BINARY-LONG.
01 N-OK                    PIC 9(6) VALUE 0.
01 N-FAIL                  PIC 9(6) VALUE 0.
01 N-SKIP                  PIC 9(6) VALUE 0.
01 WS-SHAPE                PIC 9.
PROCEDURE DIVISION.
MAIN.
    ACCEPT WS-PATH FROM COMMAND-LINE
    OPEN INPUT FIXTURE
    PERFORM UNTIL WS-EOF = 1
        READ FIXTURE
            AT END MOVE 1 TO WS-EOF
            NOT AT END PERFORM ONE-LINE
        END-READ
    END-PERFORM
    CLOSE FIXTURE
    DISPLAY "cobol fixtures: ok " N-OK " failed " N-FAIL " not callable " N-SKIP
    IF N-FAIL > 0 OR N-OK = 0
        MOVE 1 TO RETURN-CODE
    END-IF
    STOP RUN.

ONE-LINE.
    IF FIX-LINE(1:1) = "#" OR FIX-LINE(1:8) = "function"
        EXIT PARAGRAPH
    END-IF
    MOVE SPACES TO WS-FN WS-ARGS WS-ERR WS-O WS-X
    UNSTRING FIX-LINE DELIMITED BY X"09"
        INTO WS-FN WS-ARGS WS-ERR WS-O WS-X
    MOVE SPACES TO WS-A1-TXT WS-A2-TXT
    UNSTRING WS-ARGS DELIMITED BY ";" OR SPACE
        INTO WS-A1-TXT WS-A2-TXT
    MOVE WS-A1-TXT TO WS-TXT
    PERFORM PARSE-INT
    MOVE WS-ACC TO WS-A1
    MOVE WS-A2-TXT TO WS-TXT
    PERFORM PARSE-INT
    MOVE WS-ACC TO WS-A2
    PERFORM SET-SHAPE
    IF WS-SHAPE = 0
        ADD 1 TO N-SKIP
        EXIT PARAGRAPH
    END-IF
*>  Arguments above the C type of a parameter cannot be passed.
    IF WS-A1 > WS-MAX64 OR WS-A2 > WS-MAX64
        ADD 1 TO N-SKIP
        EXIT PARAGRAPH
    END-IF
    MOVE WS-A1 TO U64A
    MOVE WS-A2 TO U64B
    IF WS-A1 <= WS-MAX32
        MOVE WS-A1 TO U32A
    END-IF
    IF WS-A2 <= WS-MAX32
        MOVE WS-A2 TO U32B
    END-IF
    MOVE 0 TO OUT-U64 OUT-U32 OUT-I8 OUT-I32
    PERFORM CALL-C
    IF WS-ERR = "-"
        MOVE WS-O TO WS-TXT
        PERFORM PARSE-INT
        MOVE WS-ACC TO WS-WANT
        IF WS-O(1:4) = "true"
            MOVE 1 TO WS-WANT
        END-IF
        IF WS-O(1:5) = "false"
            MOVE 0 TO WS-WANT
        END-IF
*>      A result above the u64 of the C type is an Overflow status in C.
        IF WS-WANT > WS-MAX64
            CALL "rm_sequences_error_kind" USING BY VALUE RC
                RETURNING KIND
            IF RC NOT = 0 AND KIND = 2
                ADD 1 TO N-OK
            ELSE
                ADD 1 TO N-FAIL
                DISPLAY "FAIL " FUNCTION TRIM(FIX-LINE) " rc " RC
            END-IF
        ELSE
        IF RC = 0 AND WS-GOT = WS-WANT
            ADD 1 TO N-OK
        ELSE
            ADD 1 TO N-FAIL
            DISPLAY "FAIL " FUNCTION TRIM(FIX-LINE) " rc " RC " got " WS-GOT
        END-IF
        END-IF
    ELSE
        EVALUATE TRUE
            WHEN WS-ERR(1:8) = "Overflow"
                MOVE 2 TO WS-KIND-WANT
            WHEN WS-ERR(1:7) = "NoValue"
                MOVE 3 TO WS-KIND-WANT
            WHEN OTHER
                MOVE 1 TO WS-KIND-WANT
        END-EVALUATE
        CALL "rm_sequences_error_kind" USING BY VALUE RC RETURNING KIND
        IF KIND = WS-KIND-WANT
            ADD 1 TO N-OK
        ELSE
            ADD 1 TO N-FAIL
            DISPLAY "FAIL " FUNCTION TRIM(FIX-LINE) " rc " RC
        END-IF
    END-IF.

*> WS-TXT holds an integer with an optional minus sign; WS-ACC gets its value.
PARSE-INT.
    MOVE 0 TO WS-ACC WS-NEG
    PERFORM VARYING WS-I FROM 1 BY 1
            UNTIL WS-I > 100 OR WS-TXT(WS-I:1) = SPACE
        IF WS-TXT(WS-I:1) = "-"
            MOVE 1 TO WS-NEG
        ELSE
            IF WS-TXT(WS-I:1) >= "0" AND WS-TXT(WS-I:1) <= "9"
                MOVE WS-TXT(WS-I:1) TO WS-DIGIT
                COMPUTE WS-ACC = WS-ACC * 10 + WS-DIGIT
            END-IF
        END-IF
    END-PERFORM
    IF WS-NEG = 1
        COMPUTE WS-ACC = 0 - WS-ACC
    END-IF.

*> Shape: 1 = (u64) to u64, 2 = (u32) to u64, 3 = (u64) to u32, 4 = (u64) to i8,
*> 5 = (u64) to i32, 6 = (u32, u64) to u64, 7 = (u64, u64) to u64,
*> 8 = (u32, u32) to u64, 0 = not scalar.
SET-SHAPE.
    EVALUATE WS-FN
        WHEN "totient"
        WHEN "divisor_count"
        WHEN "next_prime"
        WHEN "prev_prime"
            MOVE 1 TO WS-SHAPE
        WHEN "catalan"
        WHEN "bell"
        WHEN "factorial"
        WHEN "double_factorial"
        WHEN "subfactorial"
        WHEN "fibonacci"
        WHEN "lucas"
        WHEN "nth_prime"
            MOVE 2 TO WS-SHAPE
            IF WS-A1 > WS-MAX32
                MOVE 0 TO WS-SHAPE
            END-IF
        WHEN "omega"
        WHEN "big_omega"
            MOVE 3 TO WS-SHAPE
        WHEN "mobius"
            MOVE 4 TO WS-SHAPE
        WHEN "is_prime"
            MOVE 5 TO WS-SHAPE
        WHEN "divisor_sigma"
        WHEN "polygonal"
        WHEN "pyramidal"
            MOVE 6 TO WS-SHAPE
            IF WS-A1 > WS-MAX32
                MOVE 0 TO WS-SHAPE
            END-IF
        WHEN "binomial"
            MOVE 7 TO WS-SHAPE
        WHEN "stirling1"
        WHEN "stirling2"
            MOVE 8 TO WS-SHAPE
            IF WS-A1 > WS-MAX32 OR WS-A2 > WS-MAX32
                MOVE 0 TO WS-SHAPE
            END-IF
        WHEN OTHER
            MOVE 0 TO WS-SHAPE
    END-EVALUATE.

CALL-C.
    EVALUATE WS-FN
        WHEN "totient"
            CALL "rm_sequences_totient" USING BY VALUE U64A
                BY REFERENCE OUT-U64 RM-DETAIL RETURNING RC
        WHEN "divisor_count"
            CALL "rm_sequences_divisor_count" USING BY VALUE U64A
                BY REFERENCE OUT-U64 RM-DETAIL RETURNING RC
        WHEN "next_prime"
            CALL "rm_sequences_next_prime" USING BY VALUE U64A
                BY REFERENCE OUT-U64 RM-DETAIL RETURNING RC
        WHEN "prev_prime"
            CALL "rm_sequences_prev_prime" USING BY VALUE U64A
                BY REFERENCE OUT-U64 RM-DETAIL RETURNING RC
        WHEN "catalan"
            CALL "rm_sequences_catalan" USING BY VALUE U32A
                BY REFERENCE OUT-U64 RM-DETAIL RETURNING RC
        WHEN "bell"
            CALL "rm_sequences_bell" USING BY VALUE U32A
                BY REFERENCE OUT-U64 RM-DETAIL RETURNING RC
        WHEN "factorial"
            CALL "rm_sequences_factorial" USING BY VALUE U32A
                BY REFERENCE OUT-U64 RM-DETAIL RETURNING RC
        WHEN "double_factorial"
            CALL "rm_sequences_double_factorial" USING BY VALUE U32A
                BY REFERENCE OUT-U64 RM-DETAIL RETURNING RC
        WHEN "subfactorial"
            CALL "rm_sequences_subfactorial" USING BY VALUE U32A
                BY REFERENCE OUT-U64 RM-DETAIL RETURNING RC
        WHEN "fibonacci"
            CALL "rm_sequences_fibonacci" USING BY VALUE U32A
                BY REFERENCE OUT-U64 RM-DETAIL RETURNING RC
        WHEN "lucas"
            CALL "rm_sequences_lucas" USING BY VALUE U32A
                BY REFERENCE OUT-U64 RM-DETAIL RETURNING RC
        WHEN "nth_prime"
            CALL "rm_sequences_nth_prime" USING BY VALUE U32A
                BY REFERENCE OUT-U64 RM-DETAIL RETURNING RC
        WHEN "omega"
            CALL "rm_sequences_omega" USING BY VALUE U64A
                BY REFERENCE OUT-U32 RM-DETAIL RETURNING RC
        WHEN "big_omega"
            CALL "rm_sequences_big_omega" USING BY VALUE U64A
                BY REFERENCE OUT-U32 RM-DETAIL RETURNING RC
        WHEN "mobius"
            CALL "rm_sequences_mobius" USING BY VALUE U64A
                BY REFERENCE OUT-I8 RM-DETAIL RETURNING RC
        WHEN "is_prime"
            CALL "rm_sequences_is_prime" USING BY VALUE U64A
                BY REFERENCE OUT-I32 RM-DETAIL RETURNING RC
        WHEN "divisor_sigma"
            CALL "rm_sequences_divisor_sigma" USING BY VALUE U32A U64B
                BY REFERENCE OUT-U64 RM-DETAIL RETURNING RC
        WHEN "polygonal"
            CALL "rm_sequences_polygonal" USING BY VALUE U32A U64B
                BY REFERENCE OUT-U64 RM-DETAIL RETURNING RC
        WHEN "pyramidal"
            CALL "rm_sequences_pyramidal" USING BY VALUE U32A U64B
                BY REFERENCE OUT-U64 RM-DETAIL RETURNING RC
        WHEN "binomial"
            CALL "rm_sequences_binomial" USING BY VALUE U64A U64B
                BY REFERENCE OUT-U64 RM-DETAIL RETURNING RC
        WHEN "stirling1"
            CALL "rm_sequences_stirling1" USING BY VALUE U32A U32B
                BY REFERENCE OUT-U64 RM-DETAIL RETURNING RC
        WHEN "stirling2"
            CALL "rm_sequences_stirling2" USING BY VALUE U32A U32B
                BY REFERENCE OUT-U64 RM-DETAIL RETURNING RC
    END-EVALUATE
    EVALUATE WS-SHAPE
        WHEN 3
            MOVE OUT-U32 TO WS-GOT
        WHEN 4
            MOVE OUT-I8 TO WS-GOT
        WHEN 5
            MOVE OUT-I32 TO WS-GOT
        WHEN OTHER
            MOVE OUT-U64 TO WS-GOT
    END-EVALUATE.
