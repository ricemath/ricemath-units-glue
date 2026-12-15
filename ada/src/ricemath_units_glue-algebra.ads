--  Exact SI unit algebra. Factors and offsets are reduced rational numbers.
--  The generic selects only the precision of Factor_Value; unit data stay exact.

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
   One : constant Unit := (Dimensionless, (1, 1), 0, (0, 1));
   type Conversion_Map is record
      Ratio : Rational := (1, 1);
      Pi    : Integer := 0;
      Zero  : Rational := (0, 1);
   end record;

   --  SI a*b: add dimensions and pi powers, multiply factors; zero offset.
   --  Invalid_Input names affine a, then b. No_Value rejects integer or pi overflow.
   procedure Product (A, B : Unit; Value : out Unit; Status : out Error);
   --  SI a/b: subtract dimensions and pi powers, divide factors; zero offset.
   --  Invalid_Input names affine a, then b. No_Value rejects integer or pi overflow.
   procedure Quotient (A, B : Unit; Value : out Unit; Status : out Error);
   --  SI u**k: multiply exponents by dimensionless k and raise the factor.
   --  Invalid_Input rejects affine u even for k=0; No_Value rejects overflow.
   procedure Power_Unit
     (U : Unit; K : Integer; Value : out Unit; Status : out Error);
   --  SI u**(1/n): divide dimensions and pi by n, take exact rational roots.
   --  Invalid_Input names affine u, then n<1, then u for an inexact root.
   procedure Root
     (U : Unit; N : Integer; Value : out Unit; Status : out Error);
   --  Coherent SI scale: round factor once, then multiply by rounded pi**pi.
   --  No_Value rejects |pi|>4 or a nonnormal intermediate or final result.
   procedure Factor_Value (U : Unit; Value : out Real; Status : out Error);
   --  Same-dimension map v_to=(v_from-zero)*ratio*pi**pi, ratio=f_from/f_to.
   --  zero=offset_to*f_to/f_from-offset_from. Dimension_Mismatch comes first.
   --  No_Value rejects rational overflow or an affine map with unequal pi powers.
   procedure Conversion
     (From, To : Unit; Value : out Conversion_Map; Status : out Error);
end Ricemath_Units_Glue.Algebra;
