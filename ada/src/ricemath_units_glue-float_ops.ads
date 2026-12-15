--  Float helpers of the Rust Float trait (src/float.rs) for one real type.
--  Binary scaling uses the Ada Scaling attribute.

with Interfaces;

generic
   type Real is digits <>;
package Ricemath_Units_Glue.Float_Ops with
    SPARK_Mode => Off  --  Float arithmetic and bit casts are outside SPARK.
is
   Mantissa_Digits : constant Integer := Real'Machine_Mantissa;

   function Epsilon return Real
   is (Real'Scaling (1.0, 1 - Mantissa_Digits));
   function Tiny return Real
   is (Real'Scaling (1.0, Real'Machine_Emin - 1));
   function From_Long (V : Long_Float) return Real
   is (Real (V));
   function To_Long (X : Real) return Long_Float
   is (Long_Float (X));
   function From_Mantissa (M : Interfaces.Unsigned_64) return Real
   is (Real (Long_Float (M)));
   function Abs_Of (X : Real) return Real
   is (abs X);
   function Ldexp (X : Real; E : Integer) return Real;
   function Is_Finite (X : Real) return Boolean
   is (X'Valid and then abs X <= Real'Last);

   subtype Pi_Exponent is Integer range -8 .. 8;
   --  Pi to the power K, from the bits of the generated table; False if K is out of range.
   function Pi_Power (K : Integer; Value : out Real) return Boolean;
end Ricemath_Units_Glue.Float_Ops;
