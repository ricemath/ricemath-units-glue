      *> Replay every convert_text row of the repository fixture file through the C library.
      *> A row with an error must give that error kind; any other row must be inside the
      *> bound |y - o| <= k * (eps * scale + tiny) of its own columns.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. REPLAYCT.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT FIXTURES ASSIGN TO "tests/fixtures/values.tsv"
               ORGANIZATION IS LINE SEQUENTIAL.
       DATA DIVISION.
       FILE SECTION.
       FD FIXTURES.
       01 FIXTURE-LINE   PIC X(400).
       WORKING-STORAGE SECTION.
       COPY RMGLUE.
       01 TAB-CHAR       PIC X VALUE X"09".
       01 FIELDS.
          05 F-FUNCTION  PIC X(40).
          05 F-VALUE     PIC X(40).
          05 F-UNITS     PIC X(200).
          05 F-ERROR     PIC X(60).
          05 F-O         PIC X(60).
          05 F-SCALE     PIC X(60).
          05 F-K         PIC X(20).
       01 UNIT-FROM      PIC X(100).
       01 UNIT-TO        PIC X(100).
       01 FROM-LEN       USAGE BINARY-DOUBLE UNSIGNED.
       01 TO-LEN         USAGE BINARY-DOUBLE UNSIGNED.
       01 NAN-BITS       USAGE BINARY-DOUBLE UNSIGNED
                         VALUE 9221120237041090560.
       01 NAN-VALUE      REDEFINES NAN-BITS USAGE COMP-2.
       01 INPUT-VALUE    USAGE COMP-2.
       01 RESULT         USAGE COMP-2.
       01 EXPECTED       USAGE COMP-2.
       01 SCALE-VALUE    USAGE COMP-2.
       01 K-VALUE        USAGE COMP-2.
       01 DIFF           USAGE COMP-2.
       01 LIMIT-VALUE    USAGE COMP-2.
       01 EPS            USAGE COMP-2 VALUE 2.220446049250313E-16.
       01 TINY           USAGE COMP-2 VALUE 2.2250738585072014E-308.
       01 STATUS-CODE    USAGE BINARY-LONG.
       01 KIND-CODE      USAGE BINARY-LONG.
       01 WANT-KIND      USAGE BINARY-LONG.
       01 KIND-NAME      PIC X(30).
       01 POS-TEXT       PIC X(10).
       01 ROWS-OK        PIC 9(4) VALUE 0.
       01 ROWS-BAD       PIC 9(4) VALUE 0.
       01 AT-END         PIC X VALUE "N".
       PROCEDURE DIVISION.
       MAIN-PARA.
           OPEN INPUT FIXTURES
           PERFORM UNTIL AT-END = "Y"
               READ FIXTURES
                   AT END MOVE "Y" TO AT-END
                   NOT AT END PERFORM ONE-ROW
               END-READ
           END-PERFORM
           CLOSE FIXTURES
           DISPLAY "replay convert_text: " ROWS-OK " rows ok, "
               ROWS-BAD " rows wrong"
           IF ROWS-BAD > 0 OR ROWS-OK < 20
               MOVE 1 TO RETURN-CODE
           END-IF
           STOP RUN.
       ONE-ROW.
           IF FIXTURE-LINE(1:12) = "convert_text"
               PERFORM RUN-ROW
           END-IF.
       RUN-ROW.
           MOVE SPACES TO FIELDS
           UNSTRING FIXTURE-LINE DELIMITED BY TAB-CHAR INTO
               F-FUNCTION F-VALUE F-UNITS F-ERROR F-O F-SCALE F-K
           END-UNSTRING
           MOVE SPACES TO UNIT-FROM UNIT-TO
           UNSTRING F-UNITS DELIMITED BY "," INTO
               UNIT-FROM COUNT IN FROM-LEN UNIT-TO COUNT IN TO-LEN
           END-UNSTRING
           COMPUTE FROM-LEN =
               FUNCTION LENGTH(FUNCTION TRIM(UNIT-FROM TRAILING))
           COMPUTE TO-LEN =
               FUNCTION LENGTH(FUNCTION TRIM(UNIT-TO TRAILING))
           IF F-VALUE(1:3) = "NaN"
               MOVE NAN-VALUE TO INPUT-VALUE
           ELSE
               COMPUTE INPUT-VALUE = FUNCTION NUMVAL-F(F-VALUE)
           END-IF
           CALL STATIC "rm_unitsglue_convert_text"
               USING BY VALUE INPUT-VALUE
                     BY REFERENCE UNIT-FROM
                     BY VALUE FROM-LEN
                     BY REFERENCE UNIT-TO
                     BY VALUE TO-LEN
                     BY REFERENCE RESULT
                     BY REFERENCE DETAIL-AREA
               RETURNING STATUS-CODE
           END-CALL
           IF F-ERROR(1:1) = "-"
               PERFORM CHECK-VALUE
           ELSE
               PERFORM CHECK-ERROR
           END-IF.
       CHECK-VALUE.
           COMPUTE EXPECTED = FUNCTION NUMVAL-F(F-O)
           COMPUTE SCALE-VALUE = FUNCTION NUMVAL-F(F-SCALE)
           COMPUTE K-VALUE = FUNCTION NUMVAL-F(F-K)
           COMPUTE DIFF = FUNCTION ABS(RESULT - EXPECTED)
           COMPUTE LIMIT-VALUE = K-VALUE * (EPS * SCALE-VALUE + TINY)
           IF STATUS-CODE = RM-OK AND DIFF <= LIMIT-VALUE
               ADD 1 TO ROWS-OK
           ELSE
               ADD 1 TO ROWS-BAD
               DISPLAY "wrong row: " FUNCTION TRIM(F-UNITS)
                   " status " STATUS-CODE " result " RESULT
           END-IF.
       CHECK-ERROR.
           MOVE SPACES TO KIND-NAME POS-TEXT
           UNSTRING F-ERROR DELIMITED BY "@" OR ":" OR SPACE INTO
               KIND-NAME POS-TEXT
           END-UNSTRING
           EVALUATE FUNCTION TRIM(KIND-NAME)
               WHEN "InvalidInput"
                   MOVE RM-INVALID-INPUT TO WANT-KIND
               WHEN "Syntax"
                   MOVE RM-SYNTAX TO WANT-KIND
               WHEN "UnknownUnit"
                   MOVE RM-UNKNOWN-UNIT TO WANT-KIND
               WHEN "PrefixNotAllowed"
                   MOVE RM-PREFIX-NOT-ALLOWED TO WANT-KIND
               WHEN "AffineInCompound"
                   MOVE RM-AFFINE-IN-COMPOUND TO WANT-KIND
               WHEN "DimensionMismatch"
                   MOVE RM-DIMENSION-MISMATCH TO WANT-KIND
               WHEN "NoValue"
                   MOVE RM-NO-VALUE TO WANT-KIND
               WHEN OTHER
                   MOVE -1 TO WANT-KIND
           END-EVALUATE
           CALL STATIC "rm_unitsglue_error_kind"
               USING BY VALUE STATUS-CODE
               RETURNING KIND-CODE
           END-CALL
           IF KIND-CODE = WANT-KIND
               ADD 1 TO ROWS-OK
           ELSE
               ADD 1 TO ROWS-BAD
               DISPLAY "wrong kind: " FUNCTION TRIM(F-ERROR)
                   " got " STATUS-CODE
           END-IF.
