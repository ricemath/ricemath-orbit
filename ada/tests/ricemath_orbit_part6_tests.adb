with Ada.Directories;
with Equinoctial_Checks;
with Ricemath_Orbit.Anomaly;
with Ricemath_Orbit.Types;
with Ricemath_Orbit.Equinoctial;
package body Ricemath_Orbit_Part6_Tests is
   package T64 is new Ricemath_Orbit.Types (Long_Float);
   package T32 is new Ricemath_Orbit.Types (Float);
   package A64 is new Ricemath_Orbit.Anomaly (Long_Float);
   package A32 is new Ricemath_Orbit.Anomaly (Float);
   package Q64 is new Ricemath_Orbit.Equinoctial (Long_Float, T64, A64);
   package Q32 is new Ricemath_Orbit.Equinoctial (Float, T32, A32);
   package C64 is new Equinoctial_Checks (Long_Float, T64, Q64);
   package C32 is new Equinoctial_Checks (Float, T32, Q32);
   function Root return String is
     (if Ada.Directories.Exists ("tests/fixtures/values.tsv") then "tests/" else "../tests/");
   procedure Test64 (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      C64.Run (Root);
   end Test64;
   procedure Test32 (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      C32.Run (Root);
   end Test32;
   overriding procedure Register_Tests (T : in out Test_Case) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Test64'Access, "Equinoctial f64 fixtures and properties");
      Register_Routine (T, Test32'Access, "Equinoctial f32 fixtures and properties");
   end Register_Tests;
   overriding function Name (T : Test_Case) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Ricemath_Orbit.Equinoctial");
   end Name;
end Ricemath_Orbit_Part6_Tests;
