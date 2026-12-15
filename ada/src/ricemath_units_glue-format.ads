with Ricemath_Units_Glue.Algebra;

generic
   with package A is new Ricemath_Units_Glue.Algebra (<>);
package Ricemath_Units_Glue.Format with
    SPARK_Mode => Off  --  Unit equality uses the float algebra instance.
is
   --  SI base symbols kg*m*s*A*K*mol*cd, nonzero powers only; dimensionless is 1.
   --  Invalid_Input buf: text does not fit; buffer is unchanged on error.
   procedure Format_Base
     (D      : Dimension;
      Buf    : in out String;
      Last   : out Natural;
      Status : out Error);
   --  First equal table unit, including exact factor, offset and pi; SI mapping unchanged.
   --  Invalid_Input u: no equal unit. Aliases follow table order.
   procedure Symbol_Of (U : A.Unit; Value : out Text; Status : out Error);
end Ricemath_Units_Glue.Format;
