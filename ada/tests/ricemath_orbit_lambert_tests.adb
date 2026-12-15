with Ada.Directories;
with AUnit.Assertions;
with Lambert_Checks;
with Ricemath_Orbit.Float_Ops;
with Ricemath_Orbit.Types;
with Ricemath_Orbit.Lambert;
package body Ricemath_Orbit_Lambert_Tests is
   package T64 is new Ricemath_Orbit.Types (Long_Float);
   package T32 is new Ricemath_Orbit.Types (Float);
   package L64 is new Ricemath_Orbit.Lambert (Long_Float, T64);
   package L32 is new Ricemath_Orbit.Lambert (Float, T32);
   package C64 is new Lambert_Checks (Long_Float, T64, L64);
   package C32 is new Lambert_Checks (Float, T32, L32);
   use type T64.Direction;
   package O is new Ricemath_Orbit.Float_Ops (Long_Float);
   --  Given both real instances, when they solve the same geometries,
   --  then endpoint velocities agree within the Rust f32 comparison bound.
   procedure Precision is
      type Reals is array (Positive range <>) of Long_Float;
   begin
      for Angle of Reals'[0.5235987755982988, 1.5707963267948966, 2.356194490192345, 3.12413936106985] loop
         for D in T64.Direction loop
            declare
               B : constant T64.Vector := [O.Cos (Angle), O.Sin (Angle), 0.0];
               X : constant T64.Lambert := L64.Lambert ([1.0, 0.0, 0.0], B, 2.0, 1.0, D).Value;
               Y : constant T32.Lambert := L32.Lambert ([1.0, 0.0, 0.0], [Float (B (1)), Float (B (2)), 0.0], 2.0, 1.0,
                 (if D = T64.Prograde then T32.Prograde else T32.Retrograde)).Value;
            begin
               for J in 1 .. 3 loop
                  AUnit.Assertions.Assert (abs (X.V1 (J) - Long_Float (Y.V1 (J))) <= 1.0E-3, "f32 v1");
                  AUnit.Assertions.Assert (abs (X.V2 (J) - Long_Float (Y.V2 (J))) <= 1.0E-3, "f32 v2");
               end loop;
            end;
         end loop;
      end loop;
   end Precision;
   procedure Test_All (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Root : constant String := (if Ada.Directories.Exists ("tests/fixtures/values.tsv") then "tests/" else "../tests/");
   begin
      C64.Run (Root); C32.Run (Root); Precision;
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
