with Ada.Directories;
with AUnit.Assertions; use AUnit.Assertions;
with Equinoctial_Checks;
with Ricemath_Orbit.Anomaly, Ricemath_Orbit.Types, Ricemath_Orbit.Equinoctial;
package body Ricemath_Orbit_Part6_Tests is
   package T64 is new Ricemath_Orbit.Types (Long_Float);
   package T32 is new Ricemath_Orbit.Types (Float);
   package A64 is new Ricemath_Orbit.Anomaly (Long_Float);
   package A32 is new Ricemath_Orbit.Anomaly (Float);
   package Q64 is new Ricemath_Orbit.Equinoctial (Long_Float, T64, A64);
   package Q32 is new Ricemath_Orbit.Equinoctial (Float, T32, A32);
   package C64 is new Equinoctial_Checks (Long_Float, T64, Q64);
   package C32 is new Equinoctial_Checks (Float, T32, Q32);
   --  Given every fixture row, when replayed in both precisions, then values
   --  meet row bounds and errors match their kinds and input names.
   procedure Test_All (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Root : constant String := (if Ada.Directories.Exists
        ("tests/fixtures/values.tsv") then "tests/" else "../tests/");
      procedure Close (X : C64.Reals; Y : C32.Reals; Floor : Long_Float) is
      begin
         for J in X'Range loop
            Assert (abs (X (J) - Long_Float (Y (J))) <= 1.0E-4 *
              Long_Float'Max (Floor, Long_Float'Max (abs X (J), abs Long_Float (Y (J)))), "precision");
         end loop;
      end Close;
   begin
      C64.Run (Root); C32.Run (Root);
      for N in 0 .. 5 loop
         declare
            S : constant T64.State := C64.Sample (Long_Float (N));
            Q : constant Q32.Equinoctial_Result := Q32.State_To_Equinoctial (C32.Sample (Float (N)), 1.0);
         begin
            Close (C64.Values (Q64.State_To_Equinoctial (S, 1.0).Value), C32.Values (Q.Value), 1.0);
            Close (C64.Values (S), C32.Values (Q32.Equinoctial_To_State (Q.Value, 1.0).Value), 1.0E-15);
         end;
      end loop;
   end Test_All;
   overriding procedure Register_Tests (T : in out Test_Case) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Test_All'Access, "Equinoctial fixtures, properties and precision");
   end Register_Tests;
   overriding function Name (T : Test_Case) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin return AUnit.Format ("Ricemath_Orbit.Equinoctial"); end Name;
end Ricemath_Orbit_Part6_Tests;
