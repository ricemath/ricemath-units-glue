with Ricemath_Units_Glue.Algebra;

generic
   with package A is new Ricemath_Units_Glue.Algebra (<>);
   --  Unit equality uses the float algebra instance.
package Ricemath_Units_Glue.Format with SPARK_Mode => Off is
   --  SI base symbols kg*m*s*A*K*mol*cd, nonzero powers only; dimensionless is 1.
   --  Write at Buf'First; Last is the number of bytes written, not an index.
   --  Invalid_Input buf: text does not fit; buffer is unchanged on error.
   --  Bytes after the text are unchanged on success.
   procedure Format_Base
     (D      : Dimension;
      Buf    : in out String;
      Last   : out Natural;
      Status : out Error);
   --  First equal SI mapping (dimensions, factor, offset, pi); table order wins.
   --  Invalid_Input u if no table row has the same mapping.
   procedure Symbol_Of (U : A.Unit; Value : out Text; Status : out Error);
end Ricemath_Units_Glue.Format;
