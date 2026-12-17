      *> RmUnitsglueConversion (72 bytes). COPY RMCONV REPLACING ==:P:== BY ==name==.
       01 :P:.
          05 :P:-RATIO.
             10 :P:-RATIO-NUM-LO  USAGE BINARY-DOUBLE UNSIGNED.
             10 :P:-RATIO-NUM-HI  USAGE BINARY-DOUBLE.
             10 :P:-RATIO-DEN-LO  USAGE BINARY-DOUBLE UNSIGNED.
             10 :P:-RATIO-DEN-HI  USAGE BINARY-DOUBLE.
          05 :P:-PI               USAGE BINARY-LONG.
          05 FILLER               USAGE BINARY-LONG.
          05 :P:-ZERO.
             10 :P:-ZERO-NUM-LO   USAGE BINARY-DOUBLE UNSIGNED.
             10 :P:-ZERO-NUM-HI   USAGE BINARY-DOUBLE.
             10 :P:-ZERO-DEN-LO   USAGE BINARY-DOUBLE UNSIGNED.
             10 :P:-ZERO-DEN-HI   USAGE BINARY-DOUBLE.
