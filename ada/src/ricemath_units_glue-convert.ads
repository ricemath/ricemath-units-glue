with Ricemath_Units_Glue.Algebra;

generic
   with package A is new Ricemath_Units_Glue.Algebra (<>);
   --  Float conversion is outside SPARK.
package Ricemath_Units_Glue.Convert with SPARK_Mode => Off is
   use A;
   --  y=(value-zero)*r, from source units to target units. Round ratio and zero
   --  to Real first; r=ratio*pi**pi with a separate multiplication when pi/=0.
   --  Subtraction precedes multiplication. Rounded zero points give exact zero.
   --  Invalid_Input value precedes Dimension_Mismatch. No_Value: map overflow,
   --  nonnormal ratio or nonzero zero point, or nonfinite result.
   --  Subnormal results are accepted.
   procedure Convert
     (Value : Real; From, To : Unit; Result : out Real; Status : out Error);
   --  Exact (value-zero)*ratio in target units. Dimension_Mismatch first;
   --  No_Value: map overflow, nonzero pi, or rational arithmetic overflow.
   procedure Convert_Exact
     (Value    : Rational;
      From, To : Unit;
      Result   : out Rational;
      Status   : out Error)
   renames A.Exact_Conversion;
end Ricemath_Units_Glue.Convert;
