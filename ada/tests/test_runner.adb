with Ada.Command_Line;
with Fixture_Support;
with Ada.Exceptions;
with Ada.Containers.Vectors;
with Ada.Strings.Unbounded;
with Ada.Strings.Fixed;
with Ada.Text_IO;
with AUnit.Assertions;
with AUnit.Reporter.Text;
with AUnit.Run;
with AUnit.Test_Caller;
with AUnit.Test_Fixtures;
with AUnit.Test_Suites;
with Ricemath_Units_Glue; use Ricemath_Units_Glue;
procedure Test_Runner is
   use AUnit.Assertions;
   package Caller is new AUnit.Test_Caller (AUnit.Test_Fixtures.Test_Fixture);
   procedure Check (Got, Want, Msg : String) is
   begin
      Assert (Got = Want, Msg);
   end Check;
   procedure Check_Real (Got, Want : Long_Float; Msg : String) is
   begin
      Assert (Got = Want, Msg);
   end Check_Real;
   generic
      type Real is digits <>;
   procedure Check_Real_Constants;
   procedure Check_Real_Constants is
   begin
      Check_Real (Long_Float (Real (Max_Pi_Power)), 8.0, "pi power as Real");
      Check_Real (Long_Float (Real (Max_Unit_Pi)), 4.0, "unit pi as Real");
      Check_Real (Long_Float (Real (Base_Count)), 7.0, "count as Real");
   end Check_Real_Constants;
   procedure Check_Float is new Check_Real_Constants (Float);
   procedure Check_Long_Float is new Check_Real_Constants (Long_Float);
   procedure Check_Dim (Got, Want : Dimension; Msg : String) is
   begin
      Assert (Got = Want, Msg);
   end Check_Dim;
   procedure Test_Version (T : in out AUnit.Test_Fixtures.Test_Fixture) is
      pragma Unreferenced (T);
   begin
      Check (Version, "0.1.1", "Version equals Cargo.toml");
   end Test_Version;
   procedure Test_Texts (T : in out AUnit.Test_Fixtures.Test_Fixture) is
      pragma Unreferenced (T);
      Syn : constant Error :=
        (Kind => Syntax, Syntax_Position => 3, Syntax_Reason => To_Text ("r"));
      Mis : constant Error := (Kind => Dimension_Mismatch, From => Length, To => Speed);
      Unk : constant Error := (Kind => Unknown_Unit, Position => 0);
      Pre : constant Error := (Kind => Prefix_Not_Allowed, Position => 1);
      Aff : constant Error := (Kind => Affine_In_Compound, Position => 2);
      Nov : constant Error := (Kind => No_Value, No_Value_Reason => To_Text ("r"));
   begin
      Check (Message (Invalid ("l", "r")), "invalid input l: r", "invalid input");
      Check (Message (Syn), "syntax error at byte 3: r", "syntax");
      Check (Message (Unk), "unknown unit at byte 0", "unknown unit");
      Check (Message (Pre), "the unit at byte 1 takes no prefix", "prefix");
      Check (Message (Aff),
             "the affine unit at byte 2 is in a compound expression "
             & "(use delta_degC or delta_degF)", "affine");
      Check (Message (Mis),
             "dimension mismatch: [0, 1, 0, 0, 0, 0, 0] and [0, 1, -1, 0, 0, 0, 0]",
             "mismatch");
      Check (Message (Nov), "no value: r", "no value");
      Check (Message (Too_Large),
             "no value: an exact result does not fit in its integer type", "too large");
      Check (Message (Not_Finite),
             "no value: the result is not a finite normal value of the type", "not finite");
   end Test_Texts;
   procedure Test_Constants (T : in out AUnit.Test_Fixtures.Test_Fixture) is
      pragma Unreferenced (T);
   begin
      Check_Float;
      Check_Long_Float;
      Check_Dim (Force, [1, 1, -2, 0, 0, 0, 0], "force");
      Check_Dim (Power, [1, 2, -3, 0, 0, 0, 0], "power");
      Check_Dim (Pressure, [1, -1, -2, 0, 0, 0, 0], "pressure");
      Check_Dim (Energy, [1, 2, -2, 0, 0, 0, 0], "energy");
   end Test_Constants;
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
   --  Given empty fields and comments, when split, then no column is lost.
   procedure Reader_And_Bounds (T : in out AUnit.Test_Fixtures.Test_Fixture) is
      pragma Unreferenced (T);
      C : constant Cells := Split (Tab & "a" & Tab);
   begin
      Assert (C.Length = 3, "empty columns retained");
      Assert (Field (C, 1) = "" and then Field (C, 3) = "", "empty text");
      Assert (Column (Split ("function" & Tab & "value"), "value") = 2, "column");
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
      --  Given each fixture, when read, then its count equals the Go test count.
      Assert (Count ("tests/fixtures/values.tsv") = 1478, "f64 rows");
      Assert (Count ("tests/fixtures/values_f32.tsv") = 1476, "f32 rows");
      Assert (Count ("tests/fixtures/exact.tsv") = 708, "exact rows");
      --  Given a replay result, when checked, then O and X bounds both apply.
      Assert (Float_Matches (1.0, 1.0, 1.0, 4.0, False), "equal value");
      Assert (not Float_Matches (2.0, 1.0, 1.0, 4.0, False), "outside O");
      Assert
        (Float_Matches (1.0, 1.0, 1.0, 4.0, True, (Present => True, Value => 2.0)), "X oracle gap");
      Assert (not Float_Matches (Number ("NaN").Value, 1.0, 1.0, 4.0, True), "NaN");
      Assert (Exact_Matches ("abc", "abc"), "exact text");
      Assert (not Exact_Matches ("abc", "abd"), "unequal text");
   end Reader_And_Bounds;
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
        (F, "function" & Tab & "args" & Tab & "error" & Tab & "value" & Tab & "x");
      Ada.Text_IO.Put_Line (F, "bad");
      Ada.Text_IO.Close (F);
      begin
         Read ("target/ada/bad.tsv", Row'Access);
         Assert (False, "bad row accepted");
      exception
         when E : Fixture_Error =>
            Assert
              (Ada.Strings.Fixed.Index (Ada.Exceptions.Exception_Message (E), "line 3") > 0,
               "line number");
      end;
   end Bad_Row;
   package Tables is new Ada.Containers.Vectors (Positive, Cells);
   use Ada.Strings.Unbounded;
   procedure Probe (Path, Name : String; Single : Boolean) is
      Rows                        : Tables.Vector;
      Next                        : Positive := 1;
      Wrong                       : Boolean := False;
      Expected_Errors, Expected_X : Natural := 0;
      procedure Save (C : Cells; Line : Positive) is
         pragma Unreferenced (Line);
      begin
         if Field (C, 1) = Name then
            Rows.Append (C);
         end if;
      end Save;
      function Call (Value : Optional_Number; Args : String) return Result is
         C     : constant Cells := Rows.Element (Next);
         Exact : constant Boolean := C.Length = 5;
         E     : constant Positive := (if Exact then 3 else 4);
      begin
         Next := Next + 1;
         Assert (Args = Field (C, (if Exact then 2 else 3)), "replay args");
         Assert (Exact or else Value.Present = Number (Field (C, 2)).Present, "optional input");
         if Wrong then
            return (Failure, To_Unbounded_String ("wrong"));
         elsif Field (C, E) /= "-" then
            Expected_Errors := Expected_Errors + 1;
            return (Failure, To_Unbounded_String (Field (C, E)));
         end if;
         if Number (Field (C, (if Exact then 5 else 8))).Present then
            Expected_X := Expected_X + 1;
         end if;
         if Exact then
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
      Assert (R.Error_Rows = Expected_Errors and then R.X_Rows = Expected_X, "replay route counts");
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
   --  Given real rows, when replayed, then valid results pass and wrong results fail.
   procedure Replays (T : in out AUnit.Test_Fixtures.Test_Fixture) is
      pragma Unreferenced (T);
   begin
      Probe ("tests/fixtures/values.tsv", "factor_value", False);
      Probe ("tests/fixtures/values_f32.tsv", "factor_value", True);
      Probe ("tests/fixtures/values.tsv", "convert", False);
      Probe ("tests/fixtures/values_f32.tsv", "convert", True);
      Probe ("tests/fixtures/exact.tsv", "find_unit", False);
   end Replays;
   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      Result : constant AUnit.Test_Suites.Access_Test_Suite := new AUnit.Test_Suites.Test_Suite;
   begin
      Result.Add_Test (Caller.Create ("Version", Test_Version'Access));
      Result.Add_Test (Caller.Create ("Error texts", Test_Texts'Access));
      Result.Add_Test (Caller.Create ("Constants", Test_Constants'Access));
      Result.Add_Test (Caller.Create ("Reader and bounds", Reader_And_Bounds'Access));
      Result.Add_Test (Caller.Create ("Fixture bad row", Bad_Row'Access));
      Result.Add_Test (Caller.Create ("Replay fixtures", Replays'Access));
      return Result;
   end Suite;
   function Run is new AUnit.Run.Test_Runner_With_Status (Suite);
   Reporter : AUnit.Reporter.Text.Text_Reporter;
   Status   : constant AUnit.Status := Run (Reporter);
begin
   if AUnit."/=" (Status, AUnit.Success) then
      Ada.Command_Line.Set_Exit_Status (Ada.Command_Line.Failure);
   end if;
end Test_Runner;
