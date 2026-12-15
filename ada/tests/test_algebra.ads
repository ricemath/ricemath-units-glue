with AUnit.Test_Fixtures;
with Ricemath_Units_Glue.Algebra;
package Test_Algebra is
   function Part (S : String; N : Positive; Sep : Character) return String;
   generic type Real is digits <>;
   package Checks is
      package A is new Ricemath_Units_Glue.Algebra (Real);
      function Rat (S : String) return A.Rational;
      function Decode (S : String) return A.Unit;
      function Unit_Of (S : String) return A.Unit;
      procedure Run (Fixtures : Boolean);
   end Checks;
   procedure Test_Replay (T : in out AUnit.Test_Fixtures.Test_Fixture);
   procedure Test_Properties (T : in out AUnit.Test_Fixtures.Test_Fixture);
end Test_Algebra;
