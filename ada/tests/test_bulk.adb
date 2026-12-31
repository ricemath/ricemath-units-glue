with AUnit.Assertions; use AUnit.Assertions;
with Ricemath_Units_Glue.Algebra;
with Ricemath_Units_Glue.Bulk;
package body Test_Bulk is
   package A is new Ricemath_Units_Glue.Algebra (Long_Float);
   package B is new Ricemath_Units_Glue.Bulk (A);
   procedure Replay (T : in out AUnit.Test_Fixtures.Test_Fixture) is
      pragma Unreferenced (T);
   begin
      Assert (B.Bulk_Find ("convert") = 0, "bulk id");
   end Replay;
   procedure Edges (T : in out AUnit.Test_Fixtures.Test_Fixture) is
      pragma Unreferenced (T);
   begin
      Assert (B.Bulk_Shape (99) = -1, "unknown shape");
   end Edges;
end Test_Bulk;
