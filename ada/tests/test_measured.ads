--  Test code: the measured conversion (a value with its standard deviation).
--  The rows come from the Rust library (RICEMATH_UNITS_GLUE_MEASURED names measured_results.tsv).
with AUnit.Test_Fixtures;

package Test_Measured is
   --  Given the Rust rows, when Ada converts each, then value and std_dev have equal bits.
   procedure Test_Replay (T : in out AUnit.Test_Fixtures.Test_Fixture);
   --  Given std_dev 0, a temperature difference and a bad std_dev, the rules of the task hold.
   procedure Test_Edges (T : in out AUnit.Test_Fixtures.Test_Fixture);
end Test_Measured;
