*> Replays tests/generated/named_numbers.tsv against the C library: the 64-bit and
*> 128-bit forms of motzkin and schroeder, zigzag, bernoulli, genocchi, and one
*> bad input for each kind of call. The path of the file is the command line argument.
IDENTIFICATION DIVISION.
PROGRAM-ID. TESTNAMED.
ENVIRONMENT DIVISION.
INPUT-OUTPUT SECTION.
FILE-CONTROL.
    SELECT TABLE-FILE ASSIGN TO DYNAMIC WS-PATH
        ORGANIZATION IS LINE SEQUENTIAL.
DATA DIVISION.
FILE SECTION.
FD TABLE-FILE.
01 TAB-LINE                PIC X(4096).
WORKING-STORAGE SECTION.
COPY RMSEQDET.
01 WS-PATH                 PIC X(512).
01 WS-EOF                  PIC 9 VALUE 0.
01 WS-FN                   PIC X(40).
01 WS-NTXT                 PIC X(40).
01 WS-VAL                  PIC X(1100).
01 WS-NUM                  PIC X(1100).
01 WS-DEN                  PIC X(1100).
01 WS-LEN                  PIC 9(4).
01 WS-NLEN                 PIC 9(4).
01 WS-N                    PIC 9(4).
01 WS-N32                  USAGE BINARY-LONG UNSIGNED.
01 WS-WORK-LEN             USAGE BINARY-DOUBLE UNSIGNED.
01 WS-WANT                 PIC S9(18).
01 WS-DWANT                PIC S9(18).
01 WS-NEG                  PIC 9.
01 WS-FITS                 PIC 9.
01 OUT-U64                 USAGE BINARY-DOUBLE UNSIGNED.
01 OUT-WIDE.
    05 OUT-LO              USAGE BINARY-DOUBLE UNSIGNED.
    05 OUT-HI              USAGE BINARY-DOUBLE SIGNED.
01 DEN-WIDE.
    05 DEN-LO              USAGE BINARY-DOUBLE UNSIGNED.
    05 DEN-HI              USAGE BINARY-DOUBLE UNSIGNED.
01 WORK-TABLE.
    05 WORK-ENTRY OCCURS 300 TIMES.
        COPY RMSEQU128.
01 RC                      USAGE BINARY-LONG.
01 KIND                    USAGE BINARY-LONG.
01 N-OK                    PIC 9(6) VALUE 0.
01 N-FAIL                  PIC 9(6) VALUE 0.
PROCEDURE DIVISION.
MAIN.
    ACCEPT WS-PATH FROM COMMAND-LINE
    OPEN INPUT TABLE-FILE
    PERFORM UNTIL WS-EOF = 1
        READ TABLE-FILE
            AT END MOVE 1 TO WS-EOF
            NOT AT END PERFORM ONE-LINE
        END-READ
    END-PERFORM
    CLOSE TABLE-FILE
    PERFORM BAD-INPUT
    DISPLAY "cobol named: ok " N-OK " failed " N-FAIL
    IF N-FAIL > 0 OR N-OK < 300
        MOVE 1 TO RETURN-CODE
    END-IF
    STOP RUN.

ONE-LINE.
    IF TAB-LINE(1:1) = "#" OR TAB-LINE(1:8) = "function"
        EXIT PARAGRAPH
    END-IF
    MOVE SPACES TO WS-FN WS-NTXT WS-VAL
    UNSTRING TAB-LINE DELIMITED BY X"09" INTO WS-FN WS-NTXT WS-VAL
    IF WS-FN(1:11) = "prime_count"
        EXIT PARAGRAPH
    END-IF
    COMPUTE WS-N = FUNCTION NUMVAL(WS-NTXT)
    MOVE WS-N TO WS-N32
    MOVE 0 TO WS-LEN
    INSPECT WS-VAL TALLYING WS-LEN FOR CHARACTERS BEFORE INITIAL SPACE
    EVALUATE WS-FN
        WHEN "motzkin"
            PERFORM TEST-U64-MOTZKIN
        WHEN "schroeder_large"
            PERFORM TEST-U64-LARGE
        WHEN "schroeder_small"
            PERFORM TEST-U64-SMALL
        WHEN "zigzag"
            PERFORM TEST-U64-ZIGZAG
        WHEN "zigzag_work_len"
            PERFORM TEST-WORK-LEN
        WHEN "genocchi"
            PERFORM TEST-GENOCCHI
        WHEN "bernoulli"
            PERFORM TEST-BERNOULLI
    END-EVALUATE.

*> A result with more than 18 digits is not compared digit by digit: for the
*> 64-bit forms it must be an Overflow or the exact number.
SET-FITS.
    MOVE 0 TO WS-FITS
    IF WS-LEN <= 18
        MOVE 1 TO WS-FITS
        COMPUTE WS-WANT = FUNCTION NUMVAL(WS-VAL)
    END-IF.

CHECK-U64.
    PERFORM SET-FITS
    IF WS-LEN > 20 OR (WS-LEN = 20 AND WS-VAL(1:20) > "18446744073709551615")
        CALL "rm_sequences_error_kind" USING BY VALUE RC RETURNING KIND
        IF RC NOT = 0 AND KIND = 2
            ADD 1 TO N-OK
        ELSE
            ADD 1 TO N-FAIL
            DISPLAY "FAIL " WS-FN " " WS-NTXT " want overflow"
        END-IF
    ELSE
        IF RC = 0 AND (WS-FITS = 0 OR OUT-U64 = WS-WANT)
            ADD 1 TO N-OK
        ELSE
            ADD 1 TO N-FAIL
            DISPLAY "FAIL " WS-FN " " WS-NTXT " got " OUT-U64
        END-IF
    END-IF.

TEST-U64-MOTZKIN.
    MOVE 0 TO OUT-U64
    CALL "rm_sequences_motzkin" USING BY VALUE WS-N32
        BY REFERENCE OUT-U64 BY REFERENCE RM-DETAIL RETURNING RC
    PERFORM CHECK-U64.

TEST-U64-LARGE.
    MOVE 0 TO OUT-U64
    CALL "rm_sequences_schroeder_large" USING BY VALUE WS-N32
        BY REFERENCE OUT-U64 BY REFERENCE RM-DETAIL RETURNING RC
    PERFORM CHECK-U64.

TEST-U64-SMALL.
    MOVE 0 TO OUT-U64
    CALL "rm_sequences_schroeder_small" USING BY VALUE WS-N32
        BY REFERENCE OUT-U64 BY REFERENCE RM-DETAIL RETURNING RC
    PERFORM CHECK-U64.

TEST-WORK-LEN.
    MOVE 0 TO WS-WORK-LEN
    CALL "rm_sequences_zigzag_work_len" USING BY VALUE WS-N32
        BY REFERENCE WS-WORK-LEN BY REFERENCE RM-DETAIL RETURNING RC
    PERFORM SET-FITS
    IF RC = 0 AND WS-WORK-LEN = WS-WANT
        ADD 1 TO N-OK
    ELSE
        ADD 1 TO N-FAIL
        DISPLAY "FAIL zigzag_work_len " WS-NTXT " got " WS-WORK-LEN
    END-IF.

TEST-U64-ZIGZAG.
    MOVE 0 TO OUT-U64
    COMPUTE WS-WORK-LEN = 2 * (WS-N + 1)
    CALL "rm_sequences_zigzag" USING BY VALUE WS-N32
        BY REFERENCE WORK-TABLE BY VALUE WS-WORK-LEN
        BY REFERENCE OUT-U64 BY REFERENCE RM-DETAIL RETURNING RC
    PERFORM CHECK-U64.

TEST-GENOCCHI.
    MOVE 0 TO OUT-LO OUT-HI
    COMPUTE WS-WORK-LEN = 2 * (WS-N + 1)
    CALL "rm_sequences_genocchi" USING BY VALUE WS-N32
        BY REFERENCE WORK-TABLE BY VALUE WS-WORK-LEN
        BY REFERENCE OUT-WIDE BY REFERENCE RM-DETAIL RETURNING RC
    MOVE WS-VAL TO WS-NUM
    PERFORM CHECK-WIDE.

TEST-BERNOULLI.
    MOVE 0 TO OUT-LO OUT-HI DEN-LO DEN-HI
    MOVE SPACES TO WS-NUM WS-DEN
    UNSTRING WS-VAL DELIMITED BY "/" INTO WS-NUM WS-DEN
    COMPUTE WS-WORK-LEN = 2 * (WS-N + 1)
    CALL "rm_sequences_bernoulli" USING BY VALUE WS-N32
        BY REFERENCE WORK-TABLE BY VALUE WS-WORK-LEN
        BY REFERENCE OUT-WIDE BY REFERENCE DEN-WIDE
        BY REFERENCE RM-DETAIL RETURNING RC
    PERFORM CHECK-WIDE
    IF RC = 0 AND WS-FITS = 1
        MOVE 0 TO WS-LEN
        INSPECT WS-DEN TALLYING WS-LEN FOR CHARACTERS BEFORE INITIAL SPACE
        IF WS-LEN <= 18
            COMPUTE WS-DWANT = FUNCTION NUMVAL(WS-DEN)
            IF DEN-HI NOT = 0 OR DEN-LO NOT = WS-DWANT
                ADD 1 TO N-FAIL
                DISPLAY "FAIL bernoulli denominator " WS-NTXT
            END-IF
        END-IF
    END-IF.

*> The number is a text in WS-NUM. A number of at most 18 digits is compared
*> by both halves; a larger one must be an exact result or an Overflow.
CHECK-WIDE.
    MOVE 0 TO WS-NLEN
    INSPECT WS-NUM TALLYING WS-NLEN FOR CHARACTERS BEFORE INITIAL SPACE
    MOVE 0 TO WS-FITS
    IF WS-NLEN <= 18
        MOVE 1 TO WS-FITS
        COMPUTE WS-WANT = FUNCTION NUMVAL(WS-NUM)
    END-IF
    IF RC NOT = 0
        CALL "rm_sequences_error_kind" USING BY VALUE RC RETURNING KIND
        IF KIND = 2 AND WS-FITS = 0
            ADD 1 TO N-OK
        ELSE
            ADD 1 TO N-FAIL
            DISPLAY "FAIL " WS-FN " " WS-NTXT " status " RC
        END-IF
    ELSE
        IF WS-FITS = 0
            ADD 1 TO N-OK
        ELSE
            IF WS-WANT >= 0 AND OUT-HI = 0 AND OUT-LO = WS-WANT
                ADD 1 TO N-OK
            ELSE
                IF WS-WANT < 0 AND OUT-HI = -1
                    COMPUTE WS-DWANT = OUT-LO - 18446744073709551616
                    IF WS-DWANT = WS-WANT
                        ADD 1 TO N-OK
                    ELSE
                        ADD 1 TO N-FAIL
                        DISPLAY "FAIL " WS-FN " " WS-NTXT " negative"
                    END-IF
                ELSE
                    ADD 1 TO N-FAIL
                    DISPLAY "FAIL " WS-FN " " WS-NTXT " got " OUT-LO
                END-IF
            END-IF
        END-IF
    END-IF.

*> A work table that is too short gives the status invalid input (kind 1).
BAD-INPUT.
    MOVE 0 TO WS-WORK-LEN
    MOVE 10 TO WS-N32
    CALL "rm_sequences_zigzag" USING BY VALUE WS-N32
        BY REFERENCE WORK-TABLE BY VALUE WS-WORK-LEN
        BY REFERENCE OUT-U64 BY REFERENCE RM-DETAIL RETURNING RC
    CALL "rm_sequences_error_kind" USING BY VALUE RC RETURNING KIND
    IF KIND = 1
        ADD 1 TO N-OK
    ELSE
        ADD 1 TO N-FAIL
        DISPLAY "FAIL zigzag short work, kind " KIND
    END-IF
    CALL "rm_sequences_genocchi" USING BY VALUE WS-N32
        BY REFERENCE WORK-TABLE BY VALUE WS-WORK-LEN
        BY REFERENCE OUT-WIDE BY REFERENCE RM-DETAIL RETURNING RC
    CALL "rm_sequences_error_kind" USING BY VALUE RC RETURNING KIND
    IF KIND = 1
        ADD 1 TO N-OK
    ELSE
        ADD 1 TO N-FAIL
        DISPLAY "FAIL genocchi short work, kind " KIND
    END-IF.
