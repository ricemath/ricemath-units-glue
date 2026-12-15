with Ricemath_Units_Glue.Algebra;

generic
   with package A is new Ricemath_Units_Glue.Algebra (<>);
package Ricemath_Units_Glue.Convert with
    SPARK_Mode => Off  --  Float conversion is outside SPARK.
is
   --  y=(value-zero)*ratio*pi**pi, from source units to target units.
   --  Invalid_Input value precedes Dimension_Mismatch; No_Value: overflow/nonfinite.
   procedure Convert
     (Value    : A.Real;
      From, To : A.Unit;
      Result   : out A.Real;
      Status   : out Error);
   --  Exact (value-zero)*ratio in target units. Dimension_Mismatch first;
   --  No_Value: map overflow, nonzero pi, or rational arithmetic overflow.
   procedure Convert_Exact
     (Value    : A.Rational;
      From, To : A.Unit;
      Result   : out A.Rational;
      Status   : out Error);
end Ricemath_Units_Glue.Convert;
