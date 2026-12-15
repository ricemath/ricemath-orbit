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
     (if Ada.Directories.Exists ("tests/fixtures/values.tsv")
      then "tests/" else "../tests/");

   --  Given all fixture rows, when replayed in either precision, then values
   --  meet their row bounds and errors match their kinds and input names.
   procedure Test_F64 (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      C64.Run (Root);
   end Test_F64;

   procedure Test_F32 (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      C32.Run (Root);
   end Test_F32;

   --  Port of state_round_trips_and_precision, including Cartesian outputs.
   procedure Test_Precision (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      for N in 0 .. 5 loop
         declare
            S : constant T64.State := C64.Sample (Long_Float (N));
            Q : constant Q32.Equinoctial_Result :=
              Q32.State_To_Equinoctial (C32.Sample (Float (N)), 1.0);
            Back : constant T32.State := Q32.Equinoctial_To_State (Q.Value, 1.0).Value;
            X : constant C64.Reals := C64.Values (Q64.State_To_Equinoctial (S, 1.0).Value);
            Y : constant C32.Reals := C32.Values (Q.Value);
         begin
            for J in X'Range loop
               Assert (abs (X (J) - Long_Float (Y (J))) <=
                       1.0E-4 * Long_Float'Max (abs X (J), 1.0),
                       "equinoctial precision");
            end loop;
            for J in S.R'Range loop
               Assert (abs (S.R (J) - Long_Float (Back.R (J))) <=
                       1.0E-4 * Long_Float'Max
                         (1.0E-15, Long_Float'Max (abs S.R (J), abs Long_Float (Back.R (J)))),
                       "position precision");
               Assert (abs (S.V (J) - Long_Float (Back.V (J))) <=
                       1.0E-4 * Long_Float'Max
                         (1.0E-15, Long_Float'Max (abs S.V (J), abs Long_Float (Back.V (J)))),
                       "velocity precision");
            end loop;
         end;
      end loop;
   end Test_Precision;

   overriding procedure Register_Tests (T : in out Test_Case) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Test_F64'Access, "Equinoctial f64 fixtures and properties");
      Register_Routine (T, Test_F32'Access, "Equinoctial f32 fixtures and properties");
      Register_Routine (T, Test_Precision'Access, "Equinoctial precision");
   end Register_Tests;

   overriding function Name (T : Test_Case) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Ricemath_Orbit.Equinoctial");
   end Name;
end Ricemath_Orbit_Part6_Tests;
