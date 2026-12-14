with AUnit.Assertions;
with AUnit.Test_Cases;
with Ricemath_Units_Glue;            use Ricemath_Units_Glue;
with Ricemath_Units_Glue.Float_Glue;
with Ricemath_Units_Glue.Long_Float_Glue;

package body Glue_Tests is
   use AUnit.Assertions;

   --  The Rust texts, typed from src/error.rs (Display) and the Rust tests.
   procedure Test_Version (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Assert (Version = "0.1.1", "Version equals Cargo.toml");
   end Test_Version;

   procedure Test_Texts (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Syn : constant Error :=
        (Kind => Syntax, Syntax_Position => 3, Syntax_Reason => To_Text ("r"));
      Mis : constant Error := (Kind => Dimension_Mismatch, From => Length, To => Speed);
   begin
      Assert (Message (Invalid ("l", "r")) = "invalid input l: r", "invalid input");
      Assert (Message (Syn) = "syntax error at byte 3: r", "syntax");
      Assert (Message ((Kind => Unknown_Unit, Position => 0)) = "unknown unit at byte 0",
              "unknown unit");
      Assert (Message ((Kind => Prefix_Not_Allowed, Position => 1))
              = "the unit at byte 1 takes no prefix", "prefix");
      Assert (Message ((Kind => Affine_In_Compound, Position => 2))
              = "the affine unit at byte 2 is in a compound expression "
                & "(use delta_degC or delta_degF)", "affine");
      Assert (Message (Mis) = "dimension mismatch: [0, 1, 0, 0, 0, 0, 0] and [0, 1, -1, 0, 0, 0, 0]",
              "mismatch");
      Assert (Message ((Kind => No_Value, No_Value_Reason => To_Text ("r"))) = "no value: r",
              "no value");
      Assert (Message (Too_Large)
              = "no value: an exact result does not fit in its integer type", "too large");
      Assert (Message (Not_Finite)
              = "no value: the result is not a finite normal value of the type", "not finite");
   end Test_Texts;

   procedure Test_Constants (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Assert (Max_Pi_Power = 8 and Max_Unit_Pi = 4 and Base_Count = 7, "integer constants");
      Assert (Ricemath_Units_Glue.Float_Glue.Max_Pi_Power_Real = 8.0, "Float pi power");
      Assert (Ricemath_Units_Glue.Float_Glue.Max_Unit_Pi_Real = 4.0, "Float unit pi");
      Assert (Ricemath_Units_Glue.Long_Float_Glue.Max_Pi_Power_Real = 8.0, "Long_Float pi power");
      Assert (Ricemath_Units_Glue.Long_Float_Glue.Base_Count_Real = 7.0, "Long_Float count");
      Assert (Force = [1, 1, -2, 0, 0, 0, 0] and Power = [1, 2, -3, 0, 0, 0, 0]
              and Pressure = [1, -1, -2, 0, 0, 0, 0] and Energy = [1, 2, -2, 0, 0, 0, 0],
              "dimension constants");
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
