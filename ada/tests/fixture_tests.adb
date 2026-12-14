with Ada.Exceptions;
with Ada.Containers.Vectors;
with Ada.Strings.Unbounded;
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
      Assert
        (Column (Split ("function" & Tab & "value"), "value") = 2, "column");
      Assert (Column (C, "absent") = 0, "absent column");
      Assert (not Number ("-").Present, "dash is absent");
      begin
         Assert (not Number ("").Present, "empty numeric field accepted");
         Assert (False, "empty numeric field accepted");
      exception
         when Fixture_Error =>
            null;
      end;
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
      Ada.Text_IO.Put_Line
        (F,
         "function"
         & Tab
         & "args"
         & Tab
         & "error"
         & Tab
         & "value"
         & Tab
         & "x");
      Ada.Text_IO.Put_Line (F, "bad");
      Ada.Text_IO.Close (F);
      begin
         Read ("target/ada/bad.tsv", Row'Access);
         Assert (False, "bad row accepted");
      exception
         when E : Fixture_Error =>
            Assert
              (Ada.Strings.Fixed.Index
                 (Ada.Exceptions.Exception_Message (E), "line 3")
               > 0,
               "line number");
      end;
   end Bad_Row;

   --  Given a replay result, when checked, then O and X bounds both apply.
   procedure Bounds (T : in out AUnit.Test_Fixtures.Test_Fixture) is
      pragma Unreferenced (T);
   begin
      Assert (Float_Matches (1.0, 1.0, 1.0, 4.0, False), "equal value");
      Assert (not Float_Matches (2.0, 1.0, 1.0, 4.0, False), "outside O");
      Assert
        (Float_Matches
           (1.0, 1.0, 1.0, 4.0, True, (Present => True, Value => 2.0)),
         "X oracle gap");
      Assert
        (not Float_Matches (Number ("NaN").Value, 1.0, 1.0, 4.0, True), "NaN");
      Assert (Exact_Matches ("abc", "abc"), "exact text");
      Assert (not Exact_Matches ("abc", "abd"), "unequal text");
   end Bounds;

   --  Given real rows, when replayed, then valid results pass and wrong results fail.
   procedure Replays (T : in out AUnit.Test_Fixtures.Test_Fixture) is
      pragma Unreferenced (T);
      package Tables is new Ada.Containers.Vectors (Positive, Cells);
      use Ada.Strings.Unbounded;
      procedure Probe (Path, Name : String; Single : Boolean) is
         Rows                        : Tables.Vector;
         Next                        : Positive := 1;
         Wrong                       : Boolean := False;
         Expected_Errors, Expected_X : Natural := 0;
         procedure Save (C : Cells; Line : Positive) is
            pragma Unreferenced (Line);
            E : constant Positive := (if C.Length = 5 then 3 else 4);
            X : constant Positive := (if C.Length = 5 then 5 else 8);
         begin
            if Field (C, 1) = Name then
               Rows.Append (C);
               if Field (C, E) /= "-" then
                  Expected_Errors := Expected_Errors + 1;
               elsif Number (Field (C, X)).Present then
                  Expected_X := Expected_X + 1;
               end if;
            end if;
         end Save;
         function Call (Value : Optional_Number; Args : String) return Result
         is
            C     : constant Cells := Rows.Element (Next);
            Exact : constant Boolean := C.Length = 5;
            E     : constant Positive := (if Exact then 3 else 4);
         begin
            Next := Next + 1;
            Assert (Args = Field (C, (if Exact then 2 else 3)), "replay args");
            Assert
              (Exact or else Value.Present = Number (Field (C, 2)).Present,
               "optional input");
            if Wrong then
               return (Failure, To_Unbounded_String ("wrong"));
            elsif Field (C, E) /= "-" then
               return (Failure, To_Unbounded_String (Field (C, E)));
            elsif Exact then
               return (Exact_Value, To_Unbounded_String (Field (C, 4)));
            else
               return (Float_Value, Number (Field (C, 5)).Value);
            end if;
         end Call;
         R                           : Report;
      begin
         Read (Path, Save'Access);
         R := Replay (Path, Name, Single, Call'Access);
         Assert (R.Rows = Natural (Rows.Length), "replay count");
         Assert
           (R.Error_Rows = Expected_Errors and then R.X_Rows = Expected_X,
            "replay route counts");
         Assert (R.Worst = 0.0, "oracle gives zero error");
         Wrong := True;
         Next := 1;
         begin
            R := Replay (Path, Name, Single, Call'Access);
            Assert (False, "wrong replay accepted");
         exception
            when Fixture_Error =>
               null;
         end;
      end Probe;
   begin
      Probe ("tests/fixtures/values.tsv", "factor_value", False);
      Probe ("tests/fixtures/values_f32.tsv", "factor_value", True);
      Probe ("tests/fixtures/values.tsv", "convert", False);
      Probe ("tests/fixtures/values_f32.tsv", "convert", True);
      Probe ("tests/fixtures/exact.tsv", "find_unit", False);
   end Replays;

   procedure Add_To (Suite : AUnit.Test_Suites.Access_Test_Suite) is
   begin
      Suite.Add_Test (Caller.Create ("Fixture counts", Counts'Access));
      Suite.Add_Test (Caller.Create ("Fixture fields", Fields'Access));
      Suite.Add_Test (Caller.Create ("Fixture bad row", Bad_Row'Access));
      Suite.Add_Test (Caller.Create ("Replay bounds", Bounds'Access));
      Suite.Add_Test (Caller.Create ("Replay fixtures", Replays'Access));
   end Add_To;
end Fixture_Tests;
