with Ricemath_Units_Glue.Algebra;

generic
   with package A is new Ricemath_Units_Glue.Algebra (<>);
   --  Unit equality uses the float algebra instance.
package Ricemath_Units_Glue.Format with SPARK_Mode => Off is
   --  SI base symbols kg*m*s*A*K*mol*cd, nonzero powers only; dimensionless is 1.
   --  Invalid_Input buf: text does not fit; buffer is unchanged on error.
   procedure Format_Base
     (D      : Dimension;
      Buf    : in out String;
      Last   : out Natural;
      Status : out Error);
   --  First equal SI mapping (factor, offset, pi); Invalid_Input u if absent. Table order wins.
   procedure Symbol_Of (U : A.Unit; Value : out Text; Status : out Error);
end Ricemath_Units_Glue.Format;
