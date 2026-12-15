--  Float helpers of the Rust Float trait (src/float.rs) for one real type.
--  src/ calls no libm function, so no math function is needed here.

with Interfaces;

generic
   type Real is digits <>;
package Ricemath_Units_Glue.Float_Ops with
    SPARK_Mode => Off  --  Float arithmetic and bit casts are outside SPARK.
is
   Mantissa_Digits : constant Integer := Real'Machine_Mantissa;

   function Epsilon return Real;
   function Tiny return Real;
   function From_Long (V : Long_Float) return Real;
   function To_Long (X : Real) return Long_Float;
   function From_Mantissa (M : Interfaces.Unsigned_64) return Real;
   function Abs_Of (X : Real) return Real;
   function Ldexp (X : Real; E : Integer) return Real;
   function Is_Finite (X : Real) return Boolean;

   subtype Pi_Exponent is Integer range -8 .. 8;
   --  Pi to the power K, from the bits of the generated table; False if K is out of range.
   function Pi_Power (K : Integer; Value : out Real) return Boolean;
end Ricemath_Units_Glue.Float_Ops;
