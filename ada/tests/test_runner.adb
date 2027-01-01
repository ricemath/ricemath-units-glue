with Ada.Command_Line;
with AUnit.Assertions;
with AUnit.Reporter.Text;
with AUnit.Run;
with AUnit.Test_Caller;
with AUnit.Test_Fixtures;
with AUnit.Test_Suites;
with Test_Fixture_Reader;
with Test_Algebra;
with Test_Measured;
with Test_Bulk;
with Test_Documentation;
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
      Check (Version, "0.1.2", "Version equals Cargo.toml");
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
   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      Result : constant AUnit.Test_Suites.Access_Test_Suite := new AUnit.Test_Suites.Test_Suite;
   begin
      Result.Add_Test (Caller.Create ("Version", Test_Version'Access));
      Result.Add_Test (Caller.Create ("Error texts", Test_Texts'Access));
      Result.Add_Test (Caller.Create ("Constants", Test_Constants'Access));
      Result.Add_Test (Caller.Create ("Fixture row counts", Test_Fixture_Reader.Test_Row_Counts'Access));
      Result.Add_Test (Caller.Create ("Bad fixture row", Test_Fixture_Reader.Test_Bad_Row'Access));
      Result.Add_Test (Caller.Create ("Fixture numbers", Test_Fixture_Reader.Test_Special_Numbers'Access));
      Result.Add_Test (Caller.Create ("Replay rows", Test_Fixture_Reader.Test_Replay_Rows'Access));
      Result.Add_Test (Caller.Create ("Float helpers", Test_Fixture_Reader.Test_Float_Ops'Access));
      Result.Add_Test (Caller.Create ("Algebra, conversion, format, lookup fixtures", Test_Algebra.Test_Replay'Access));
      Result.Add_Test (Caller.Create ("Algebra, conversion, format, lookup properties", Test_Algebra.Test_Properties'Access));
      Result.Add_Test (Caller.Create ("Measured rows replay", Test_Measured.Test_Replay'Access));
      Result.Add_Test (Caller.Create ("Measured edge cases", Test_Measured.Test_Edges'Access));
      Result.Add_Test (Caller.Create ("Ada documentation", Test_Documentation.Check'Access));
      Result.Add_Test (Caller.Create ("Bulk replay", Test_Bulk.Replay'Access));
      Result.Add_Test (Caller.Create ("Bulk edges", Test_Bulk.Edges'Access));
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
