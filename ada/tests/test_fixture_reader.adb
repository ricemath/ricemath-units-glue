with Ada.Exceptions;
with Ada.Numerics;
with Ada.Text_IO;
with AUnit.Assertions; use AUnit.Assertions;
with Fixture_Reader; use Fixture_Reader;
with Replay;
with Ricemath_Units_Glue.Float_Ops;

package body Test_Fixture_Reader is
   Dir : constant String := "tests/fixtures/";

   --  Same counts as the Go reader (go/internal/fixture) on the same files.
   procedure Test_Row_Counts (T : in out AUnit.Test_Fixtures.Test_Fixture) is
      pragma Unreferenced (T);
   begin
      Assert (Row_Count (Dir & "exact.tsv") = 708, "exact.tsv rows");
      Assert (Row_Count (Dir & "values.tsv") = 1478, "values.tsv rows");
      Assert (Row_Count (Dir & "values_f32.tsv") = 1476, "values_f32.tsv rows");
   end Test_Row_Counts;

   procedure Test_Bad_Row (T : in out AUnit.Test_Fixtures.Test_Fixture) is
      pragma Unreferenced (T);
      Name : constant String := "bad_fixture_test.tsv";
      F    : Ada.Text_IO.File_Type;
      Tab  : constant Character := Character'Val (9);
      Raised : Boolean := False;
   begin
      Ada.Text_IO.Create (F, Ada.Text_IO.Out_File, Name);
      Ada.Text_IO.Put_Line (F, "# comment");
      Ada.Text_IO.Put_Line (F, "a" & Tab & "b");
      Ada.Text_IO.Put_Line (F, "1" & Tab & "2");
      Ada.Text_IO.Put_Line (F, "3");
      Ada.Text_IO.Close (F);
      begin
         if Row_Count (Name) = 0 then
            null;
         end if;
      exception
         when E : Bad_Row =>
            Raised := True;
            declare
               Msg : constant String := Ada.Exceptions.Exception_Message (E);
            begin
               Assert (Msg = Name & " line 4: got 1 fields, want 2", Msg);
            end;
      end;
      Assert (Raised, "bad row raises");
      Ada.Text_IO.Open (F, Ada.Text_IO.In_File, Name);
      Ada.Text_IO.Delete (F);
   end Test_Bad_Row;

   procedure Test_Special_Numbers (T : in out AUnit.Test_Fixtures.Test_Fixture) is
      pragma Unreferenced (T);
      Nan : constant Long_Float := To_Number ("NaN");
   begin
      Assert (Nan /= Nan, "NaN");
      Assert (To_Number ("inf") > Long_Float'Last, "inf");
      Assert (To_Number ("-inf") < -Long_Float'Last, "-inf");
      Assert (To_Number ("1.5e3") = 1500.0, "number");
      Assert (Field ("a" & Character'Val (9) & Character'Val (9) & "c", 2) = "", "empty field");
      Assert (Field ("a" & Character'Val (9) & Character'Val (9) & "c", 3) = "c", "last field");
   end Test_Special_Numbers;

   --  The first factor_value row has o = 1: Y = o is inside the bound, Y = 2 is not.
   procedure Test_Replay_Rows (T : in out AUnit.Test_Fixtures.Test_Fixture) is
      pragma Unreferenced (T);
      R : constant String := Row (Dir & "values.tsv", 1);
   begin
      Assert (Replay.Row_Ok (R, To_Number (Field (R, 5)), 2.0 ** (-52), 2.0 ** (-1022)), "exact");
      Assert (not Replay.Row_Ok (R, 2.0, 2.0 ** (-52), 2.0 ** (-1022)), "far");
      Assert (not Replay.Within (To_Number ("NaN"), 1.0, 1.0), "NaN fails");
   end Test_Replay_Rows;

   generic
      type Real is digits <>;
   procedure Check_Ops (Name : String);
   procedure Check_Ops (Name : String) is
      package Ops is new Ricemath_Units_Glue.Float_Ops (Real);
   begin
      Assert (Ops.Ldexp (0.75, 4) = 12.0, Name & " ldexp");
      Assert (not Ops.Is_Finite (Ops.Ldexp (0.5, 2000)), Name & " ldexp overflow");
      Assert (Ops.Abs_Of (-2.5) = 2.5, Name & " abs");
      Assert (Ops.Is_Finite (1.0), Name & " finite");
      declare
         V0, V1, V8 : Real;
         function Has (K : Integer) return Boolean is
            V : Real;
         begin
            return Ops.Pi_Power (K, V);
         end Has;
      begin
         Assert (Ops.Pi_Power (0, V0) and then V0 = 1.0, Name & " pi^0");
         Assert (Ops.Pi_Power (1, V1) and then V1 = Real (Ada.Numerics.Pi), Name & " pi^1");
         Assert (Ops.Pi_Power (-8, V8) and then V8 > 0.0, Name & " pi^-8");
         Assert (not Has (9), Name & " pi^9");
         Assert (not Has (-9), Name & " pi^-9");
      end;
      Assert (Ops.From_Mantissa (16_777_215) = 16_777_215.0, Name & " mantissa");
   end Check_Ops;
   procedure Check_Float is new Check_Ops (Float);
   procedure Check_Long is new Check_Ops (Long_Float);

   procedure Test_Float_Ops (T : in out AUnit.Test_Fixtures.Test_Fixture) is
      pragma Unreferenced (T);
   begin
      Check_Float ("Float");
      Check_Long ("Long_Float");
   end Test_Float_Ops;
end Test_Fixture_Reader;
