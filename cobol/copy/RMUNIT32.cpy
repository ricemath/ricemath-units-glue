      *> RmUnitsglueUnit_f32 (104 bytes, float value). COPY RMUNIT32 REPLACING ==:P:== BY ==name==.
       01 :P:.
          05 :P:-EXPONENT       USAGE BINARY-LONG OCCURS 7 TIMES.
          05 :P:-PI             USAGE BINARY-LONG.
          05 :P:-FACTOR-NUM.
             10 :P:-FN-LO       USAGE BINARY-DOUBLE UNSIGNED.
             10 :P:-FN-HI       USAGE BINARY-DOUBLE.
          05 :P:-FACTOR-DEN.
             10 :P:-FD-LO       USAGE BINARY-DOUBLE UNSIGNED.
             10 :P:-FD-HI       USAGE BINARY-DOUBLE.
          05 :P:-OFFSET-NUM.
             10 :P:-ON-LO       USAGE BINARY-DOUBLE UNSIGNED.
             10 :P:-ON-HI       USAGE BINARY-DOUBLE.
          05 :P:-OFFSET-DEN.
             10 :P:-OD-LO       USAGE BINARY-DOUBLE UNSIGNED.
             10 :P:-OD-HI       USAGE BINARY-DOUBLE.
          05 :P:-VALUE          USAGE COMP-1.
          05 FILLER             USAGE BINARY-LONG.
