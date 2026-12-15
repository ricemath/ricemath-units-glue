with Ricemath_Units_Glue.Algebra;

generic
   with package A is new Ricemath_Units_Glue.Algebra (<>);
   --  Evaluation calls the float algebra instance.
package Ricemath_Units_Glue.Parse with SPARK_Mode => Off is
   --  SI=(v+offset)*factor*pi**pi. Powers precede *, /; these act left to right.
   --  Syntax, lookup and affine errors have byte positions; No_Value: overflow.
   procedure Parse_Unit
     (Text : String; Value : out A.Unit; Status : out Error);
   --  Target value=(value-zero)*ratio*pi**pi. Check finite value, from, then to.
   --  Invalid_Input value, parser errors, Dimension_Mismatch or No_Value.
   procedure Convert_Text
     (Value    : A.Real;
      From, To : String;
      Result   : out A.Real;
      Status   : out Error);
end Ricemath_Units_Glue.Parse;
