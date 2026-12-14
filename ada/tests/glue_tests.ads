with AUnit.Test_Cases;

package Glue_Tests is
   type Glue_Case is new AUnit.Test_Cases.Test_Case with null record;

   overriding function Name (T : Glue_Case) return AUnit.Message_String;
   overriding procedure Register_Tests (T : in out Glue_Case);
end Glue_Tests;
