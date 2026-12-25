--  Exact SI algebra; reduced rational factors are positive, offsets may be signed.

generic
   type Real is digits <>;
package Ricemath_Units_Glue.Algebra with
    SPARK_Mode => Off  --  Float evaluation is outside SPARK.
is
   type Int128 is range -(2**127 - 1) .. 2**127 - 1;
   type Rational is record
      Num : Int128 := 0;
      Den : Int128 range 1 .. Int128'Last := 1;
   end record;
   type Unit is record
      Dims   : Dimension := Dimensionless;
      Factor : Rational := (1, 1);
      Pi     : Integer := 0;
      Offset : Rational := (0, 1);
   end record;
   --  A value with its standard deviation, in the unit of the value; 0 means exact.
   type Measured is record
      Value   : Real := 0.0;
      Std_Dev : Real := 0.0;
   end record;
   One : constant Unit := (Dimensionless, (1, 1), 0, (0, 1));
   type Conversion_Map is record
      Ratio : Rational := (1, 1);
      Pi    : Integer := 0;
      Zero  : Rational := (0, 1);
   end record;
   --  SI a*b: add exponents, multiply factors. Invalid_Input: affine a/b; No_Value: overflow.
   procedure Product (A, B : Unit; Value : out Unit; Status : out Error);
   --  SI a/b: subtract exponents, divide factors. Invalid_Input: affine a/b; No_Value: overflow.
   procedure Quotient (A, B : Unit; Value : out Unit; Status : out Error);
   --  SI u**k: scale exponents and raise factor. Invalid_Input: affine u; No_Value: overflow.
   procedure Power_Unit
     (U : Unit; K : Integer; Value : out Unit; Status : out Error);
   --  SI u**(1/n): divide exponents, root factor. Invalid_Input: affine u, n<1, inexact u.
   procedure Root
     (U : Unit; N : Integer; Value : out Unit; Status : out Error);
   --  SI scale: round factor, multiply pi**pi. No_Value: |pi|>4 or nonnormal value.
   procedure Factor_Value (U : Unit; Value : out Real; Status : out Error);
   --  Same-dimension map v_to=(v_from-zero)*ratio*pi**pi, ratio=f_from/f_to.
   --  zero=offset_to*f_to/f_from-offset_from. Dimension_Mismatch comes first.
   --  No_Value rejects rational overflow or an affine map with unequal pi powers.
   procedure Conversion
     (From, To : Unit; Value : out Conversion_Map; Status : out Error);
   --  Exact target value=(value-zero)*ratio; Dimension_Mismatch or No_Value.
   procedure Exact_Conversion
     (Value    : Rational;
      From, To : Unit;
      Result   : out Rational;
      Status   : out Error);
end Ricemath_Units_Glue.Algebra;
