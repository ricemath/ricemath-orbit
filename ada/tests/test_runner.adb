with Ada.Command_Line, AUnit;
with AUnit.Reporter.Text;
with AUnit.Run;
with Ricemath_Orbit_Suite;

procedure Test_Runner is
   function Run is new AUnit.Run.Test_Runner_With_Status (Ricemath_Orbit_Suite.Suite);
   Reporter : AUnit.Reporter.Text.Text_Reporter;
   use type AUnit.Status;
begin
   Ada.Command_Line.Set_Exit_Status
     (if Run (Reporter) = AUnit.Success then 0 else 1);
end Test_Runner;
