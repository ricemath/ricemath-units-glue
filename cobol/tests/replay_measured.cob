      *> Replay every measured row that the Rust library computed (file named by the variable
      *> RICEMATH_UNITS_GLUE_MEASURED) through rm_unitsglue_convert_text_u. A row with status ok
      *> must give the same bits for value and std_dev; any other row must give InvalidInput
      *> with the field std_dev. Then run the edge cases.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. REPLAYMU.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT ROWS ASSIGN TO DYNAMIC ROWS-NAME
               ORGANIZATION IS LINE SEQUENTIAL.
       DATA DIVISION.
       FILE SECTION.
       FD ROWS.
       01 ROW-LINE       PIC X(300).
       WORKING-STORAGE SECTION.
       COPY RMGLUE.
       01 ROWS-NAME      PIC X(300).
       01 TAB-CHAR       PIC X VALUE X"09".
       01 FIELDS.
          05 F-TAG       PIC X(4).
          05 F-FROM      PIC X(100).
          05 F-TO        PIC X(100).
          05 F-VALUE     PIC X(16).
          05 F-DEV       PIC X(16).
          05 F-STATUS    PIC X(40).
          05 F-OUT-VAL   PIC X(16).
          05 F-OUT-DEV   PIC X(16).
       01 FROM-LEN       USAGE BINARY-DOUBLE UNSIGNED.
       01 TO-LEN         USAGE BINARY-DOUBLE UNSIGNED.
       01 IN-VALUE       USAGE COMP-2.
       01 IN-DEV         USAGE COMP-2.
       01 IN-VALUE-BITS  REDEFINES IN-VALUE USAGE BINARY-DOUBLE UNSIGNED.
       01 IN-DEV-BITS    REDEFINES IN-DEV USAGE BINARY-DOUBLE UNSIGNED.
       01 PLAIN-RESULT   USAGE COMP-2.
       01 PLAIN-BITS     REDEFINES PLAIN-RESULT USAGE BINARY-DOUBLE UNSIGNED.
       01 HEX-TEXT       PIC X(16).
       01 HEX-BITS       USAGE BINARY-DOUBLE UNSIGNED.
       01 HEX-I          PIC 99.
       01 HEX-DIGIT      PIC 99.
       01 VAL-BITS       USAGE BINARY-DOUBLE UNSIGNED.
       01 DEV-BITS       USAGE BINARY-DOUBLE UNSIGNED.
       01 STATUS-CODE    USAGE BINARY-LONG.
       01 KIND-CODE      USAGE BINARY-LONG.
       01 UNIT-FROM      PIC X(100).
       01 UNIT-TO        PIC X(100).
       01 ROWS-OK        PIC 9(5) VALUE 0.
       01 ROWS-BAD       PIC 9(5) VALUE 0.
       01 AT-END         PIC X VALUE "N".
       01 EDGE-BAD       PIC 9 VALUE 0.
       01 DIFF           USAGE COMP-2.
       PROCEDURE DIVISION.
       MAIN-PARA.
           ACCEPT ROWS-NAME FROM ENVIRONMENT "RICEMATH_UNITS_GLUE_MEASURED"
           IF ROWS-NAME = SPACES
               DISPLAY "RICEMATH_UNITS_GLUE_MEASURED is not set"
               MOVE 1 TO RETURN-CODE
               STOP RUN
           END-IF
           OPEN INPUT ROWS
           PERFORM UNTIL AT-END = "Y"
               READ ROWS
                   AT END MOVE "Y" TO AT-END
                   NOT AT END PERFORM ONE-ROW
               END-READ
           END-PERFORM
           CLOSE ROWS
           DISPLAY "replay measured: " ROWS-OK " rows ok, "
               ROWS-BAD " rows wrong"
           PERFORM EDGE-CASES
           IF ROWS-BAD > 0 OR ROWS-OK < 1000 OR EDGE-BAD > 0
               MOVE 1 TO RETURN-CODE
           END-IF
           STOP RUN.
       ONE-ROW.
           IF ROW-LINE(1:2) = "M" & TAB-CHAR
               PERFORM RUN-ROW
           END-IF.
       RUN-ROW.
           MOVE SPACES TO FIELDS
           UNSTRING ROW-LINE DELIMITED BY TAB-CHAR INTO
               F-TAG F-FROM F-TO F-VALUE F-DEV F-STATUS F-OUT-VAL F-OUT-DEV
           END-UNSTRING
           MOVE F-VALUE TO HEX-TEXT
           PERFORM FROM-HEX
           MOVE HEX-BITS TO IN-VALUE-BITS
           MOVE F-DEV TO HEX-TEXT
           PERFORM FROM-HEX
           MOVE HEX-BITS TO IN-DEV-BITS
           MOVE F-FROM TO UNIT-FROM
           MOVE F-TO TO UNIT-TO
           PERFORM CALL-U
           IF F-STATUS(1:2) = "ok"
               MOVE F-OUT-VAL TO HEX-TEXT
               PERFORM FROM-HEX
               MOVE HEX-BITS TO VAL-BITS
               MOVE F-OUT-DEV TO HEX-TEXT
               PERFORM FROM-HEX
               MOVE HEX-BITS TO DEV-BITS
               PERFORM CHECK-OK
           ELSE
               PERFORM CHECK-ERR
           END-IF.
       CALL-U.
           COMPUTE FROM-LEN =
               FUNCTION LENGTH(FUNCTION TRIM(UNIT-FROM TRAILING))
           COMPUTE TO-LEN =
               FUNCTION LENGTH(FUNCTION TRIM(UNIT-TO TRAILING))
           MOVE 0 TO MEAS-VALUE MEAS-STD-DEV
           CALL STATIC "rm_unitsglue_convert_text_u"
               USING BY VALUE IN-VALUE
                     BY VALUE IN-DEV
                     BY REFERENCE UNIT-FROM
                     BY VALUE FROM-LEN
                     BY REFERENCE UNIT-TO
                     BY VALUE TO-LEN
                     BY REFERENCE MEASURED-OUT
                     BY REFERENCE DETAIL-AREA
               RETURNING STATUS-CODE
           END-CALL.
       CHECK-OK.
           MOVE MEAS-VALUE TO PLAIN-RESULT
           IF STATUS-CODE = RM-OK AND PLAIN-BITS = VAL-BITS
               MOVE MEAS-STD-DEV TO PLAIN-RESULT
               IF PLAIN-BITS = DEV-BITS
                   ADD 1 TO ROWS-OK
               ELSE
                   PERFORM BAD-ROW
               END-IF
           ELSE
               PERFORM BAD-ROW
           END-IF.
       CHECK-ERR.
           CALL STATIC "rm_unitsglue_error_kind"
               USING BY VALUE STATUS-CODE
               RETURNING KIND-CODE
           END-CALL
           IF KIND-CODE = RM-INVALID-INPUT
              AND DETAIL-FIELD(1:7) = "std_dev"
               ADD 1 TO ROWS-OK
           ELSE
               PERFORM BAD-ROW
           END-IF.
       BAD-ROW.
           ADD 1 TO ROWS-BAD
           DISPLAY "wrong row: " FUNCTION TRIM(F-FROM) " "
               FUNCTION TRIM(F-TO) " " F-VALUE " " F-DEV " status "
               STATUS-CODE.
       FROM-HEX.
           MOVE 0 TO HEX-BITS
           PERFORM VARYING HEX-I FROM 1 BY 1 UNTIL HEX-I > 16
               EVALUATE TRUE
                   WHEN HEX-TEXT(HEX-I:1) >= "0" AND
                        HEX-TEXT(HEX-I:1) <= "9"
                       COMPUTE HEX-DIGIT =
                           FUNCTION ORD(HEX-TEXT(HEX-I:1))
                           - FUNCTION ORD("0")
                   WHEN OTHER
                       COMPUTE HEX-DIGIT =
                           FUNCTION ORD(HEX-TEXT(HEX-I:1))
                           - FUNCTION ORD("a") + 10
               END-EVALUATE
               COMPUTE HEX-BITS = HEX-BITS * 16 + HEX-DIGIT
           END-PERFORM.
       EDGE-CASES.
      *> std_dev 0 is exact: the value has the bits of the plain call.
           MOVE "degF" TO UNIT-FROM
           MOVE "degC" TO UNIT-TO
           MOVE 68 TO IN-VALUE
           MOVE 0 TO IN-DEV
           PERFORM CALL-U
           MOVE 4 TO FROM-LEN
           MOVE 4 TO TO-LEN
           CALL STATIC "rm_unitsglue_convert_text"
               USING BY VALUE IN-VALUE
                     BY REFERENCE UNIT-FROM
                     BY VALUE FROM-LEN
                     BY REFERENCE UNIT-TO
                     BY VALUE TO-LEN
                     BY REFERENCE PLAIN-RESULT
                     BY REFERENCE DETAIL-AREA
               RETURNING KIND-CODE
           END-CALL
           MOVE MEAS-VALUE TO DIFF
           IF STATUS-CODE = RM-OK AND MEAS-STD-DEV = 0
              AND MEAS-VALUE = PLAIN-RESULT
               DISPLAY "edge ok: std_dev 0 is exact"
           ELSE
               DISPLAY "edge wrong: std_dev 0"
               MOVE 1 TO EDGE-BAD
           END-IF
      *> A temperature std_dev is a difference: factor only, no offset.
           MOVE 68 TO IN-VALUE
           MOVE 1.8 TO IN-DEV
           PERFORM CALL-U
           COMPUTE DIFF = FUNCTION ABS(MEAS-STD-DEV - 1)
           IF STATUS-CODE = RM-OK AND DIFF < 1E-12
               DISPLAY "edge ok: temperature std_dev has no offset"
           ELSE
               DISPLAY "edge wrong: temperature std_dev " MEAS-STD-DEV
               MOVE 1 TO EDGE-BAD
           END-IF
           MOVE "m" TO UNIT-FROM
           MOVE "km" TO UNIT-TO
           MOVE SPACES TO UNIT-FROM(2:)
           MOVE SPACES TO UNIT-TO(3:)
           MOVE 1 TO IN-VALUE
           MOVE -1 TO IN-DEV
           PERFORM EDGE-BAD-DEV
           MOVE 9218868437227405312 TO IN-DEV-BITS
           PERFORM EDGE-BAD-DEV
           MOVE 9221120237041090560 TO IN-DEV-BITS
           PERFORM EDGE-BAD-DEV.
       EDGE-BAD-DEV.
           MOVE SPACES TO DETAIL-FIELD
           PERFORM CALL-U
           CALL STATIC "rm_unitsglue_error_kind"
               USING BY VALUE STATUS-CODE
               RETURNING KIND-CODE
           END-CALL
           IF KIND-CODE = RM-INVALID-INPUT
              AND DETAIL-FIELD(1:7) = "std_dev"
               DISPLAY "edge ok: bad std_dev names std_dev"
           ELSE
               DISPLAY "edge wrong: bad std_dev status " STATUS-CODE
               MOVE 1 TO EDGE-BAD
           END-IF.
