with Ada.Environment_Variables;
with Ada.Strings.Fixed;
with Ada.Text_IO;
with Ada.Unchecked_Conversion;
with AUnit.Assertions;
with Interfaces;
with Fixture_Reader; use Fixture_Reader;
with Ricemath_Units_Glue;       use Ricemath_Units_Glue;
with Ricemath_Units_Glue.Algebra;
with Ricemath_Units_Glue.Parse;

package body Test_Measured is
   use AUnit.Assertions;

   package A is new Ricemath_Units_Glue.Algebra (Long_Float);
   package P is new Ricemath_Units_Glue.Parse (A);
   function To_Bits is new Ada.Unchecked_Conversion (Long_Float, Interfaces.Unsigned_64);

   Variable : constant String := "RICEMATH_UNITS_GLUE_MEASURED";

   function Number (Hex : String) return Long_Float is
      function To_Real is new Ada.Unchecked_Conversion (Interfaces.Unsigned_64, Long_Float);
   begin
      return To_Real (Interfaces.Unsigned_64'Value ("16#" & Hex & "#"));
   end Number;

   function Names_Std_Dev (E : Error) return Boolean
   is (E.Kind = Invalid_Input
       and then Image (E.Name) = "std_dev"
       and then Ada.Strings.Fixed.Index (Message (E), "std_dev") > 0);

   procedure Test_Replay (T : in out AUnit.Test_Fixtures.Test_Fixture) is
      pragma Unreferenced (T);
      File  : Ada.Text_IO.File_Type;
      Count : Natural := 0;
      Total : Integer := -1;
   begin
      Assert (Ada.Environment_Variables.Exists (Variable), Variable & " is not set");
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Ada.Environment_Variables.Value (Variable));
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Row : constant String := Ada.Text_IO.Get_Line (File);
            In_Value : A.Measured;
            Got      : A.Measured;
            E        : Error;
         begin
            if Field (Row, 1) = "M" then
               Count := Count + 1;
               In_Value := (Value => Number (Field (Row, 4)), Std_Dev => Number (Field (Row, 5)));
               P.Convert_Text (In_Value, Field (Row, 2), Field (Row, 3), Got, E);
               if Field (Row, 6) = "ok" then
                  Assert (E.Kind = Ok, Row & " " & Message (E));
                  Assert (To_Bits (Got.Value) = To_Bits (Number (Field (Row, 7)))
                          and then To_Bits (Got.Std_Dev) = To_Bits (Number (Field (Row, 8))), Row);
               else
                  Assert (Names_Std_Dev (E), Row);
               end if;
            elsif Field (Row, 1)'Length > 3 and then Field (Row, 1) (1 .. 3) = "END" then
               Total := Integer'Value (Field (Row, 1) (5 .. Field (Row, 1)'Last));
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      Assert (Count > 1000 and then Count = Total, "END line and row count");
   end Test_Replay;

   procedure Test_Edges (T : in out AUnit.Test_Fixtures.Test_Fixture) is
      pragma Unreferenced (T);
      Got, Exact : A.Measured;
      Plain      : Long_Float;
      E          : Error;
      Bad        : constant array (1 .. 3) of Long_Float :=
        [-1.0, Long_Float'Last * 2.0, 0.0];
      Zero       : Long_Float := 0.0;
   begin
      P.Convert_Text (2.5, "km", "m", Plain, E);
      Assert (E.Kind = Ok, "plain call");
      P.Convert_Text ((Value => 2.5, Std_Dev => 0.0), "km", "m", Exact, E);
      Assert (E.Kind = Ok and then Exact.Std_Dev = 0.0
              and then To_Bits (Exact.Value) = To_Bits (Plain), "std_dev 0 is exact");
      P.Convert_Text ((Value => 32.0, Std_Dev => 1.8), "degF", "degC", Got, E);
      Assert (E.Kind = Ok and then Got.Value = 0.0 and then abs (Got.Std_Dev - 1.0) < 1.0e-12,
              "temperature difference has no offset");
      Zero := Zero * 0.0;
      for I in Bad'Range loop
         P.Convert_Text
           ((Value => 1.0, Std_Dev => (if I = 3 then Zero / Zero else Bad (I))), "m", "km", Got, E);
         Assert (Names_Std_Dev (E), "bad std_dev " & I'Image);
      end loop;
   end Test_Edges;
end Test_Measured;
