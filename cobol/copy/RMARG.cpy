      *> RmUnitsglueArgument (208 bytes, double unit). COPY RMARG REPLACING ==:P:== BY ==name==.
      *> role 0 is input, 1 is output. Each text is a pointer and a byte length.
       01 :P:.
          05 :P:-CRATE-PTR      USAGE POINTER.
          05 :P:-CRATE-LEN      USAGE BINARY-DOUBLE UNSIGNED.
          05 :P:-FUNCTION-PTR   USAGE POINTER.
          05 :P:-FUNCTION-LEN   USAGE BINARY-DOUBLE UNSIGNED.
          05 :P:-VARIANT-PTR    USAGE POINTER.
          05 :P:-VARIANT-LEN    USAGE BINARY-DOUBLE UNSIGNED.
          05 :P:-NAME-PTR       USAGE POINTER.
          05 :P:-NAME-LEN       USAGE BINARY-DOUBLE UNSIGNED.
          05 :P:-STATED-PTR     USAGE POINTER.
          05 :P:-STATED-LEN     USAGE BINARY-DOUBLE UNSIGNED.
          05 :P:-EXPR-PTR       USAGE POINTER.
          05 :P:-EXPR-LEN       USAGE BINARY-DOUBLE UNSIGNED.
          05 :P:-ROLE           USAGE BINARY-LONG.
          05 FILLER             USAGE BINARY-LONG.
          05 :P:-UNIT.
             10 :P:-U-EXPONENT  USAGE BINARY-LONG OCCURS 7 TIMES.
             10 :P:-U-PI        USAGE BINARY-LONG.
             10 :P:-U-FACTORS   USAGE BINARY-DOUBLE UNSIGNED OCCURS 8 TIMES.
             10 :P:-U-VALUE     USAGE COMP-2.
