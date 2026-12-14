with Glue_Tests;

package body Glue_Suite is
   Result : aliased AUnit.Test_Suites.Test_Suite;
   Case_1 : aliased Glue_Tests.Glue_Case;

   function Suite return AUnit.Test_Suites.Access_Test_Suite is
   begin
      AUnit.Test_Suites.Add_Test (Result'Access, Case_1'Access);
      return Result'Access;
   end Suite;
end Glue_Suite;
