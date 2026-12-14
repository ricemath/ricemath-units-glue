with Ada.Exceptions;
with Ada.Strings.Fixed;
with Ada.Text_IO;
with AUnit.Assertions; use AUnit.Assertions;
with AUnit.Test_Caller;
with AUnit.Test_Fixtures;
with Fixture_Support;
package body Fixture_Tests is
   package Caller is new AUnit.Test_Caller (AUnit.Test_Fixtures.Test_Fixture);
   use Fixture_Support;
   Tab : constant Character := ASCII.HT;

   function Count (Path : String) return Natural is
      N : Natural := 0;
      procedure Row (Fields : Cells; Line : Positive) is
         pragma Unreferenced (Line);
      begin
         Assert (Fields.Length = 5 or else Fields.Length = 8, "field count");
         N := N + 1;
      end Row;
   begin
      Read (Path, Row'Access);
      return N;
   end Count;

   --  Given each fixture, when read, then its count equals the Go test count.
   procedure Counts (T : in out AUnit.Test_Fixtures.Test_Fixture) is
      pragma Unreferenced (T);
   begin
      Assert (Count ("tests/fixtures/values.tsv") = 1478, "f64 rows");
      Assert (Count ("tests/fixtures/values_f32.tsv") = 1476, "f32 rows");
      Assert (Count ("tests/fixtures/exact.tsv") = 708, "exact rows");
   end Counts;

   --  Given empty fields and comments, when split, then no column is lost.
   procedure Fields (T : in out AUnit.Test_Fixtures.Test_Fixture) is
      pragma Unreferenced (T);
      C : constant Cells := Split (Tab & "a" & Tab);
   begin
      Assert (C.Length = 3, "empty columns retained");
      Assert (Field (C, 1) = "" and then Field (C, 3) = "", "empty text");
      Assert (Column (Split ("function" & Tab & "value"), "value") = 2, "column");
      Assert (Column (C, "absent") = 0, "absent column");
      Assert (not Number ("-").Present, "dash is absent");
      Assert (Number ("NaN").Value /= Number ("NaN").Value, "NaN");
      Assert (Number ("inf").Value > Long_Float'Last, "infinity");
      Assert (Number ("-inf").Value < -Long_Float'Last, "negative infinity");
   end Fields;

   --  Given a bad row, when read, then the exception names the physical line.
   procedure Bad_Row (T : in out AUnit.Test_Fixtures.Test_Fixture) is
      pragma Unreferenced (T);
      F : Ada.Text_IO.File_Type;
      procedure Row (C : Cells; Line : Positive) is
         pragma Unreferenced (C, Line);
      begin
         Assert (False, "bad row reached callback");
      end Row;
   begin
      Ada.Text_IO.Create (F, Ada.Text_IO.Out_File, "target/ada/bad.tsv");
      Ada.Text_IO.Put_Line (F, "# comment");
      Ada.Text_IO.Put_Line (F, "function" & Tab & "value");
      Ada.Text_IO.Put_Line (F, "bad");
      Ada.Text_IO.Close (F);
      begin
         Read ("target/ada/bad.tsv", Row'Access);
         Assert (False, "bad row accepted");
      exception
         when E : Fixture_Error =>
            Assert (Ada.Strings.Fixed.Index
              (Ada.Exceptions.Exception_Message (E), "line 3") > 0, "line number");
      end;
   end Bad_Row;

   --  Given a replay result, when checked, then O and X bounds both apply.
   procedure Bounds (T : in out AUnit.Test_Fixtures.Test_Fixture) is
      pragma Unreferenced (T);
   begin
      Assert (Float_Matches (1.0, 1.0, 1.0, 4.0, False), "equal value");
      Assert (not Float_Matches (2.0, 1.0, 1.0, 4.0, False), "outside O");
      Assert (Float_Matches (1.0, 1.0, 1.0, 4.0, True,
                            (Present => True, Value => 2.0)), "X oracle gap");
      Assert (not Float_Matches (Number ("NaN").Value, 1.0, 1.0, 4.0, True), "NaN");
      Assert (Exact_Matches ("abc", "abc"), "exact text");
      Assert (not Exact_Matches ("abc", "abd"), "unequal text");
   end Bounds;

   procedure Add_To (Suite : AUnit.Test_Suites.Access_Test_Suite) is
   begin
      Suite.Add_Test (Caller.Create ("Fixture counts", Counts'Access));
      Suite.Add_Test (Caller.Create ("Fixture fields", Fields'Access));
      Suite.Add_Test (Caller.Create ("Fixture bad row", Bad_Row'Access));
      Suite.Add_Test (Caller.Create ("Replay bounds", Bounds'Access));
   end Add_To;
end Fixture_Tests;
