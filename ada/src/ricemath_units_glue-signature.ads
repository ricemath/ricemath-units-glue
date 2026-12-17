with Ricemath_Units_Glue.Algebra, Ricemath_Units_Glue.Signature_Data;

generic
   with package A is new Ricemath_Units_Glue.Algebra (<>);
package Ricemath_Units_Glue.Signature with SPARK_Mode => On is
   package Data is new Ricemath_Units_Glue.Signature_Data (A);
   subtype Argument is Data.Argument;
   --  Exact, case-sensitive selection of the contiguous stated-unit rows.
   --  Invalid_Input: krate, function, variant in that order. No arithmetic.
   procedure Arguments
     (Krate, Func, Variant : String;
      First, Last          : out Natural;
      Status               : out Error);
   --  First matching name in the selected run. Same errors, then name.
   procedure Find_Argument
     (Krate, Func, Variant, Name : String;
      Index                      : out Natural;
      Status                     : out Error);
   --  Caller to stated units: (v-zero)*ratio*pi**pi. Dimension_Mismatch;
   --  No_Value: exact overflow or a nonrational affine zero point.
   procedure Check_Argument
     (Arg    : Argument;
      U      : A.Unit;
      Value  : out A.Conversion_Map;
      Status : out Error)
   with SPARK_Mode => Off;  --  The conversion calls float algebra.
end Ricemath_Units_Glue.Signature;
