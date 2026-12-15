with Ada.Command_Line;
with AUnit; use type AUnit.Status;
with AUnit.Run;
with AUnit.Reporter.Text;
with AUnit.Test_Suites;
with Ricemath_Orbit_Lambert_Tests;
procedure Lambert_Runner is
   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      S : constant AUnit.Test_Suites.Access_Test_Suite := new AUnit.Test_Suites.Test_Suite;
   begin
      S.Add_Test (new Ricemath_Orbit_Lambert_Tests.Test_Case);
      return S;
   end Suite;
   function Run is new AUnit.Run.Test_Runner_With_Status (Suite);
   Reporter : AUnit.Reporter.Text.Text_Reporter;
begin
   Ada.Command_Line.Set_Exit_Status (if Run (Reporter) = AUnit.Success then 0 else 1);
end Lambert_Runner;
