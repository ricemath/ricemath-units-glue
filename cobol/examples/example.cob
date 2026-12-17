      *> Convert 30 psi to pascals, then try a conversion that makes no sense.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. EXAMPLE.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       COPY RMCONST.
       COPY RMDETAIL REPLACING ==:P:== BY ==DETAIL==.
       01 AMOUNT        USAGE COMP-2.
       01 RESULT        USAGE COMP-2.
       01 STATUS-CODE   USAGE BINARY-LONG.
       01 KIND-CODE     USAGE BINARY-LONG.
       01 FROM-TEXT     PIC X(3) VALUE "psi".
       01 TO-TEXT       PIC X(2) VALUE "Pa".
       01 BAD-TEXT      PIC X(2) VALUE "kg".
       01 FROM-LEN      USAGE BINARY-DOUBLE UNSIGNED.
       01 TO-LEN        USAGE BINARY-DOUBLE UNSIGNED.
       01 BAD-LEN       USAGE BINARY-DOUBLE UNSIGNED.
       01 SHOWN         PIC -(9)9.9(3).
       PROCEDURE DIVISION.
       MAIN-PARA.
           MOVE 30 TO AMOUNT
           MOVE 3 TO FROM-LEN
           MOVE 2 TO TO-LEN
           MOVE 2 TO BAD-LEN
           CALL STATIC "rm_unitsglue_convert_text"
               USING BY VALUE AMOUNT
                     BY REFERENCE FROM-TEXT
                     BY VALUE FROM-LEN
                     BY REFERENCE TO-TEXT
                     BY VALUE TO-LEN
                     BY REFERENCE RESULT
                     BY REFERENCE DETAIL
               RETURNING STATUS-CODE
           END-CALL
           IF STATUS-CODE = RM-OK
               MOVE RESULT TO SHOWN
               DISPLAY "30 psi in Pa: " SHOWN
           END-IF
           CALL STATIC "rm_unitsglue_convert_text"
               USING BY VALUE AMOUNT
                     BY REFERENCE FROM-TEXT
                     BY VALUE FROM-LEN
                     BY REFERENCE BAD-TEXT
                     BY VALUE BAD-LEN
                     BY REFERENCE RESULT
                     BY REFERENCE DETAIL
               RETURNING STATUS-CODE
           END-CALL
           CALL STATIC "rm_unitsglue_error_kind"
               USING BY VALUE STATUS-CODE
               RETURNING KIND-CODE
           END-CALL
           DISPLAY "30 psi in kg: status " STATUS-CODE " kind " KIND-CODE
           DISPLAY "reason: " FUNCTION TRIM(DETAIL-REASON)
           STOP RUN.
