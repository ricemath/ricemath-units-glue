--  Constants that depend on the float type. Generic over the float type.
generic
   type Real is digits <>;
package Ricemath_Units_Glue.Generic_Float
  with SPARK_Mode => Off  --  Float arithmetic: no proof of this unit.
is
   --  Same values as the integer constants of src/, held as Real.
   Max_Pi_Power_Real : constant Real := Real (Max_Pi_Power);
   Max_Unit_Pi_Real  : constant Real := Real (Max_Unit_Pi);
   Base_Count_Real   : constant Real := Real (Base_Count);
end Ricemath_Units_Glue.Generic_Float;
