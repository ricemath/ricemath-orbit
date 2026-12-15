with Ada.Directories;
with AUnit.Assertions; use AUnit.Assertions;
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
   --  Port of the comparisons between f32 and f64 in state_round_trips_and_precision.
   procedure Cross_Precision (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      for N in 0 .. 5 loop
         declare
            X : constant C64.Reals := C64.Values
              (Q64.State_To_Equinoctial (C64.Sample (Long_Float (N)), 1.0).Value);
            Y : constant C32.Reals := C32.Values
              (Q32.State_To_Equinoctial (C32.Sample (Float (N)), 1.0).Value);
         begin
            for J in X'Range loop
               Assert (abs (X (J) - Long_Float (Y (J))) <=
                 1.0E-4 * Long_Float'Max (abs X (J), 1.0), "equinoctial precision");
            end loop;
         end;
      end loop;
   end Cross_Precision;
   overriding procedure Register_Tests (T : in out Test_Case) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Test64'Access, "Equinoctial f64 fixtures and properties");
      Register_Routine (T, Test32'Access, "Equinoctial f32 fixtures and properties");
      Register_Routine (T, Cross_Precision'Access, "Equinoctial cross precision");
   end Register_Tests;
   overriding function Name (T : Test_Case) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Ricemath_Orbit.Equinoctial");
   end Name;
end Ricemath_Orbit_Part6_Tests;
