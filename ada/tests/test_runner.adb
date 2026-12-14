with Ada.Command_Line;
with AUnit.Reporter.Text;
with AUnit.Run;
with Glue_Tests;

procedure Test_Runner is
   function Run is new AUnit.Run.Test_Runner_With_Status (Glue_Tests.Suite);
   Reporter : AUnit.Reporter.Text.Text_Reporter;
   Status   : constant AUnit.Status := Run (Reporter);
begin
   if AUnit."/=" (Status, AUnit.Success) then
      Ada.Command_Line.Set_Exit_Status (Ada.Command_Line.Failure);
   end if;
end Test_Runner;
