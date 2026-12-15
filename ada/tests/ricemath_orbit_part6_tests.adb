with Ada.Directories;
with AUnit.Assertions; use AUnit.Assertions;
with Ricemath_Orbit.Float_Ops;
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
      package O is new Ricemath_Orbit.Float_Ops (Long_Float);
      type Reals is array (Positive range <>) of Long_Float;
      function Values (E : T64.Equinoctial) return Reals is
        ([E.P, E.F, E.G, E.H, E.K, E.L]);
   begin
      for N in 0 .. 5 loop
         declare
            I : constant Long_Float := Long_Float (N) * 6.0 / 10.0;
            E : constant Long_Float := Long_Float (N) * 18.0 / 100.0;
            Co : constant Long_Float := O.Cos (0.7);
            So : constant Long_Float := O.Sin (0.7);
            Cu : constant Long_Float := O.Cos (1.1);
            Su : constant Long_Float := O.Sin (1.1);
            Ci : constant Long_Float := O.Cos (I);
            Si : constant Long_Float := O.Sin (I);
            Rad : constant T64.Vector := [Co * Cu - So * Su * Ci, So * Cu + Co * Su * Ci, Su * Si];
            Trans : constant T64.Vector := [-Co * Su - So * Cu * Ci, -So * Su + Co * Cu * Ci, Cu * Si];
            W : constant Long_Float := 1.0 + E * O.Cos (0.3);
            S : T64.State;
            F : T32.State;
         begin
            for J in 1 .. 3 loop
               S.R (J) := 2.0 / W * Rad (J);
               S.V (J) := (E * O.Sin (0.3) * Rad (J) + W * Trans (J)) / O.Sqrt (2.0);
               F.R (J) := Float (S.R (J)); F.V (J) := Float (S.V (J));
            end loop;
            declare
               D : constant T64.Equinoctial := Q64.State_To_Equinoctial (S, 1.0).Value;
               B : constant T32.Equinoctial := Q32.State_To_Equinoctial (F, 1.0).Value;
               X : constant Reals := Values (D);
               Y : constant Reals := [Long_Float (B.P), Long_Float (B.F), Long_Float (B.G),
                 Long_Float (B.H), Long_Float (B.K), Long_Float (B.L)];
            begin
               for J in X'Range loop
                  Assert (abs (X (J) - Y (J)) <= 1.0E-4 * Long_Float'Max (abs X (J), 1.0),
                          "precision of equinoctial fields");
               end loop;
            end;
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
