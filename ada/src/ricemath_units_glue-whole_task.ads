with Ricemath_Units_Glue.Algebra;

generic
   with package A is new Ricemath_Units_Glue.Algebra (<>);
package Ricemath_Units_Glue.Whole_Task with
    SPARK_Mode => Off  --  Floating conversions are outside SPARK.
is
   use A;
   type Values is array (Natural range <>) of Real;
   type Texts is array (Natural range <>) of Text;
   type Errors is array (Natural range <>) of Error;
   type Table_Summary is record
      Converted, Failed, First_Failed : Natural := 0;
      Has_First_Failed                : Boolean := False;
      Dims                            : Dimension := Dimensionless;
   end record;
   --  Target is parsed once; row errors are values, bad results are NaN.
   --  Length/target errors leave results, errors and summary unchanged.
   procedure Convert_Table
     (Input      : Values;
      From_Units : Texts;
      To_Unit    : String;
      Output     : in out Values;
      Row_Errors : in out Errors;
      Summary    : in out Table_Summary;
      Status     : out Error);
end Ricemath_Units_Glue.Whole_Task;
