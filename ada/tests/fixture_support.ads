with Ada.Strings.Unbounded;

package Fixture_Support
  with SPARK_Mode => Off  --  Test parsing and float checks are outside SPARK.
is
   --  Test support may allocate. Library code does not use this package.
   type Cell_Array is array (1 .. 8) of Ada.Strings.Unbounded.Unbounded_String;
   type Cells is record
      Length : Natural := 0;
      Data   : Cell_Array;
   end record;
   Fixture_Error : exception;
   function Split (S : String; Separator : Character := ASCII.HT) return Cells;
   function Field (C : Cells; Index : Positive) return String;
   function Column (C : Cells; Name : String) return Natural;
   procedure Read
     (Path  : String;
      Visit : not null access procedure (C : Cells; Line : Positive));

   type Optional_Number is record
      Present : Boolean := False;
      Value   : Long_Float := 0.0;
   end record;
   function Number (S : String) return Optional_Number;
   function Float_Matches
     (Got, Oracle, Scale, K : Long_Float;
      Single                : Boolean;
      X                     : Optional_Number := (others => <>))
      return Boolean;
   function Exact_Matches (Got, Expected : String) return Boolean;

   type Result_Kind is (Float_Value, Exact_Value, Failure);
   type Result (Kind : Result_Kind := Float_Value) is record
      case Kind is
         when Float_Value =>
            Value : Long_Float;

         when Exact_Value | Failure =>
            Text : Ada.Strings.Unbounded.Unbounded_String;
      end case;
   end record;
   type Report is record
      Rows, Error_Rows, X_Rows : Natural := 0;
      Worst                    : Long_Float := 0.0;
   end record;
   --  Call receives the optional input and the units or args text of a row.
   function Replay
     (Path, Name : String;
      Single     : Boolean;
      Call       :
        not null access function
          (Value : Optional_Number; Args : String) return Result)
      return Report;
end Fixture_Support;
