with AUnit.Assertions;
with Ricemath_Units_Glue;            use Ricemath_Units_Glue;
with Ricemath_Units_Glue.Float_Glue;
with Ricemath_Units_Glue.Long_Float_Glue;

package body Glue_Tests is
   use AUnit.Assertions;

   --  Helpers: the compared values pass through a call, so no check is a static condition.
   procedure Check (Got, Want, Msg : String) is
   begin
      Assert (Got = Want, Msg);
   end Check;

   procedure Check_Int (Got, Want : Long_Long_Integer; Msg : String) is
   begin
      Assert (Got = Want, Msg);
   end Check_Int;

   procedure Check_Real (Got, Want : Long_Float; Msg : String) is
   begin
      Assert (Got = Want, Msg);
   end Check_Real;

   procedure Check_Dim (Got, Want : Dimension; Msg : String) is
   begin
      Assert (Got = Want, Msg);
   end Check_Dim;

   --  The Rust texts, typed from src/error.rs (Display) and the Rust tests.
   procedure Test_Version (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Check (Version, "0.1.1", "Version equals Cargo.toml");
   end Test_Version;

   procedure Test_Texts (T : in out AUnit.Test_Cases.Test_Case'Class) is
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

   procedure Test_Constants (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      package FG renames Ricemath_Units_Glue.Float_Glue;
      package LG renames Ricemath_Units_Glue.Long_Float_Glue;
   begin
      Check_Int (Max_Pi_Power, 8, "pi power");
      Check_Int (Max_Unit_Pi, 4, "unit pi");
      Check_Int (Base_Count, 7, "base count");
      Check_Real (Long_Float (FG.Max_Pi_Power_Real), 8.0, "Float pi power");
      Check_Real (Long_Float (FG.Max_Unit_Pi_Real), 4.0, "Float unit pi");
      Check_Real (LG.Max_Pi_Power_Real, 8.0, "Long_Float pi power");
      Check_Real (LG.Base_Count_Real, 7.0, "Long_Float count");
      Check_Dim (Force, [1, 1, -2, 0, 0, 0, 0], "force");
      Check_Dim (Power, [1, 2, -3, 0, 0, 0, 0], "power");
      Check_Dim (Pressure, [1, -1, -2, 0, 0, 0, 0], "pressure");
      Check_Dim (Energy, [1, 2, -2, 0, 0, 0, 0], "energy");
   end Test_Constants;

   overriding function Name (T : Glue_Case) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Ricemath_Units_Glue");
   end Name;

   overriding procedure Register_Tests (T : in out Glue_Case) is
   begin
      AUnit.Test_Cases.Registration.Register_Routine (T, Test_Version'Access, "Version");
      AUnit.Test_Cases.Registration.Register_Routine (T, Test_Texts'Access, "Error texts");
      AUnit.Test_Cases.Registration.Register_Routine (T, Test_Constants'Access, "Constants");
   end Register_Tests;
end Glue_Tests;
