with Interfaces;
with Ricemath_Units_Glue.Algebra;

generic
   with package A is new Ricemath_Units_Glue.Algebra (<>);
package Ricemath_Units_Glue.Bulk with
    SPARK_Mode =>
      Off  --  Floating statistics and conversion are outside SPARK.
is
   use A;
   subtype Row_Number is Interfaces.Unsigned_64;
   type Values is array (Natural range <>) of Real;
   type Values_Access is access all Values;
   type Columns is array (Natural range <>) of Values_Access;
   type Codes is array (Natural range <>) of Integer;
   type Codes_Access is access all Codes;
   type Summary is private;
   type Summaries is array (Natural range <>) of Summary;
   type Counts is array (Natural range <>) of Row_Number;
   type Limit is record
      Value              : Long_Float := 0.0;
      Below, At_Or_Above : Row_Number := 0;
   end record;
   type Limits is array (Natural range <>) of Limit;
   type Statistics (Limit_Count, Hist_Bins, Group_Count : Natural) is record
      Total                  : Summary;
      Thresholds             : Limits (1 .. Limit_Count);
      Hist_Low, Hist_High    : Long_Float := 0.0;
      Histogram              : Counts (1 .. Hist_Bins) := [others => 0];
      Hist_Below, Hist_Above : Row_Number := 0;
      Groups                 : Summaries (1 .. Group_Count);
      --  Group ids are zero based and indexed by the absolute row number.
      Group_Ids              : Codes_Access := null;
   end record;
   type Statistics_Access is access all Statistics;
   type Statistics_Columns is array (Natural range <>) of Statistics_Access;

   function Bulk_Find (Name : String) return Integer;
   function Bulk_Shape (Id : Integer) return Integer;
   --  Inputs have Rows entries or one broadcast entry. Null outputs/status omit them.
   --  Negative call codes: -1 id, -2 input count, -3 output count, -4 length,
   --  -5 null input, -7 invalid statistics. A call error leaves all outputs unchanged.
   --  Row codes: 0 success, 1 invalid, 2 dimension, 3 no value, 4 unit, 5 other.
   procedure Call_Batch
     (Id              : Integer;
      Rows            : Natural;
      Inputs, Outputs : Columns;
      Row_Status      : Codes_Access;
      Status          : out Integer);
   procedure Call_Batch_Stats
     (Id              : Integer;
      Rows            : Natural;
      Inputs, Outputs : Columns;
      Row_Status      : Codes_Access;
      First_Row       : Row_Number;
      Stats           : Statistics_Columns;
      Status          : out Integer);
   procedure Summary_Init (S : out Summary);
   procedure Summary_Merge (Into : in out Summary; Other : Summary);
   function Summary_Count (S : Summary) return Row_Number;
   function Summary_Failed (S : Summary) return Row_Number;
   --  Empty summaries (or fewer than two rows for sample deviation) give No_Value.
   procedure Summary_Mean
     (S : Summary; Value : out Long_Float; Status : out Error);
   procedure Summary_Std_Dev
     (S : Summary; Value : out Long_Float; Status : out Error);
   procedure Summary_Min
     (S      : Summary;
      Row    : out Row_Number;
      Value  : out Long_Float;
      Status : out Error);
   procedure Summary_Max
     (S      : Summary;
      Row    : out Row_Number;
      Value  : out Long_Float;
      Status : out Error);
   --  Merge matching thresholds, histogram edges and group counts, else -7.
   procedure Stats_Merge
     (Into : in out Statistics; Other : Statistics; Status : out Integer);
private
   type Summary is record
      Count, Failed              : Row_Number := 0;
      Mean, M2, Minimum, Maximum : Long_Float := 0.0;
      Min_Row, Max_Row           : Row_Number := 0;
   end record;
end Ricemath_Units_Glue.Bulk;
