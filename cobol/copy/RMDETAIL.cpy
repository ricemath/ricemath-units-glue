      *> RmUnitsglueErrorDetail (208 bytes). Use: COPY RMDETAIL REPLACING ==:P:== BY ==name==.
       01 :P:.
          05 :P:-CODE           USAGE BINARY-LONG.
          05 :P:-SET            USAGE BINARY-LONG UNSIGNED.
          05 :P:-EXPECTED       USAGE BINARY-DOUBLE UNSIGNED.
          05 :P:-FOUND          USAGE BINARY-DOUBLE UNSIGNED.
          05 :P:-INDEX          USAGE BINARY-DOUBLE UNSIGNED.
          05 :P:-EXPECTED-VALUE USAGE COMP-2.
          05 :P:-FOUND-VALUE    USAGE COMP-2.
          05 :P:-FIELD          PIC X(32).
          05 :P:-REASON         PIC X(128).
