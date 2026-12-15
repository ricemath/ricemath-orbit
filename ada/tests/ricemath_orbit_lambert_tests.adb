with Ada.Directories;
with AUnit.Test_Cases.Registration;
with Lambert_Checks;
with Ricemath_Orbit.Types;
with Ricemath_Orbit.Lambert;
package body Ricemath_Orbit_Lambert_Tests is
   package T64 is new Ricemath_Orbit.Types (Long_Float);
   package T32 is new Ricemath_Orbit.Types (Float);
   package L64 is new Ricemath_Orbit.Lambert (Long_Float, T64);
   package L32 is new Ricemath_Orbit.Lambert (Float, T32);
   package C64 is new Lambert_Checks (Long_Float, T64, L64);
   package C32 is new Lambert_Checks (Float, T32, L32);
   procedure Test_All (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Root : constant String := (if Ada.Directories.Exists ("tests/fixtures/values.tsv") then "tests/" else "../tests/");
   begin
      C64.Run (Root); C32.Run (Root);
   end Test_All;
   overriding procedure Register_Tests (T : in out Test_Case) is
   begin
      AUnit.Test_Cases.Registration.Register_Routine (T, Test_All'Access, "fixtures and physical properties, f64 and f32");
   end Register_Tests;
   overriding function Name (T : Test_Case) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Lambert");
   end Name;
end Ricemath_Orbit_Lambert_Tests;
