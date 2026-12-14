with AUnit.Test_Suites;

package Fixture_Tests
  with SPARK_Mode => Off  --  AUnit and float assertions are outside SPARK.
is
   procedure Add_To (Suite : AUnit.Test_Suites.Access_Test_Suite);
end Fixture_Tests;
