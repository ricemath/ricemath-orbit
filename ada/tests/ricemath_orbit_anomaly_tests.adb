with Ada.Directories;
with AUnit.Assertions; use AUnit.Assertions;
with Anomaly_Replay;
with Ricemath_Orbit.Anomaly;
with Ricemath_Orbit.Float_Ops;

package body Ricemath_Orbit_Anomaly_Tests is

   package A64 is new Ricemath_Orbit.Anomaly (Long_Float);
   package A32 is new Ricemath_Orbit.Anomaly (Float);
   package Ops32 is new Ricemath_Orbit.Float_Ops (Float);
   package P64 is new Anomaly_Replay (Long_Float, A64);
   package P32 is new Anomaly_Replay (Float, A32);

   function Fixture_Path (Name : String) return String is
     (if Ada.Directories.Exists ("tests/fixtures/" & Name)
      then "tests/fixtures/" & Name else "../tests/fixtures/" & Name);

   function Near (A, B, K : Long_Float) return Boolean is
     (abs (A - B) <= K * Long_Float'Epsilon * Long_Float'Max (abs B, 1.0));

   procedure Test_Replay_F64 (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Assert (P64.Run_All (Fixture_Path ("values.tsv")) = 0, "f64 fixture rows");
   end Test_Replay_F64;

   procedure Test_Replay_F32 (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Assert (P32.Run_All (Fixture_Path ("values_f32.tsv")) = 0, "f32 fixture rows");
   end Test_Replay_F32;

   procedure Test_Circle (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Xs : constant array (1 .. 6) of Long_Float := [-7.0, -1.0, 0.0, 0.5, 3.0, 100.0];
   begin
      for X of Xs loop
         Assert (A64.True_From_Eccentric (X, 0.0).Value = X, "true from eccentric");
         Assert (A64.Eccentric_From_True (X, 0.0).Value = X, "eccentric from true");
         Assert (A64.Mean_From_Eccentric (X, 0.0).Value = X, "mean from eccentric");
      end loop;
   end Test_Circle;

   procedure Test_Round_Trips (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Es : constant array (1 .. 4) of Long_Float := [0.1, 0.5, 0.9, 0.999_999];
      Xs : constant array (1 .. 8) of Long_Float :=
        [-20.0, -3.0, -0.25, 0.0, 1.0E-9, 2.0, 3.1, 13.0];
      Eh : constant array (1 .. 3) of Long_Float := [1.000_001, 1.5, 4.0];
      Hs : constant array (1 .. 6) of Long_Float := [-5.0, -0.5, 0.0, 1.0E-8, 0.75, 3.0];
   begin
      for E of Es loop
         for X of Xs loop
            declare
               Nu : constant Long_Float := A64.True_From_Eccentric (X, E).Value;
            begin
               Assert (abs (Nu - X) < 3.1415926535897932, "turns kept");
               Assert (Near (A64.Eccentric_From_True (Nu, E).Value, X, 1.0E6),
                       "ellipse round trip");
            end;
         end loop;
      end loop;
      for E of Eh loop
         for H of Hs loop
            declare
               Nu : constant Long_Float := A64.True_From_Hyperbolic (H, E).Value;
            begin
               Assert (Near (A64.Hyperbolic_From_True (Nu, E).Value, H, 1.0E8),
                       "hyperbola round trip");
            end;
         end loop;
      end loop;
   end Test_Round_Trips;

   procedure Test_Series (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Eps : constant Long_Float := Long_Float'Epsilon;
   begin
      Assert (Near (A64.Odd_Tail (1.0, -1.0), 1.0 - 0.841470984807896506652502321630, 8.0),
              "x - sin x");
      Assert (Near (A64.Odd_Tail (1.0, 1.0), 1.175201193643801456882381850595 - 1.0, 8.0),
              "sinh x - x");
      Assert (Near (A64.Mean_From_Eccentric (1.0 + Eps, 0.7).Value,
                    A64.Mean_From_Eccentric (1.0, 0.7).Value, 8.0), "join, ellipse");
      Assert (Near (A64.Mean_From_Hyperbolic (1.0 + Eps, 1.7).Value,
                    A64.Mean_From_Hyperbolic (1.0, 1.7).Value, 8.0), "join, hyperbola");
   end Test_Series;

   procedure Test_Near_Parabola (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      E     : constant Long_Float := 1.0 - 1.0 / 1_073_741_824.0;
      Eh    : constant Long_Float := 1.0 + 1.0 / 1_073_741_824.0;
      X     : constant Long_Float := 1.0E-4;
      X3    : constant Long_Float := X * X * X;
      Tail  : constant Long_Float := X3 / 6.0 - X3 * X * X / 120.0 + X3 * X3 * X / 5040.0;
      Tailh : constant Long_Float := X3 / 6.0 + X3 * X * X / 120.0 + X3 * X3 * X / 5040.0;
   begin
      Assert (Near (A64.Mean_From_Eccentric (X, E).Value, (1.0 - E) * X + E * Tail, 8.0),
              "ellipse");
      Assert (Near (A64.Mean_From_Hyperbolic (X, Eh).Value, (Eh - 1.0) * X + Eh * Tailh, 8.0),
              "hyperbola");
   end Test_Near_Parabola;

   procedure Test_Domains (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      use Ricemath_Orbit;
      R1   : constant A64.Result := A64.True_From_Eccentric (1.0, 1.0);
      R2   : constant A32.Result := A32.Mean_From_Eccentric (Ops32.NaN, 0.5);
   begin
      Assert (not R1.Ok and then R1.Err.Kind = Invalid_Input
              and then Image (R1.Err.Name) = "e", "e = 1");
      Assert (not R2.Ok and then R2.Err.Kind = Invalid_Input
              and then Image (R2.Err.Name) = "eccentric_anomaly", "NaN anomaly");
      Assert (A64.True_From_Hyperbolic (1.0, 1.0).Err.Kind = Invalid_Input, "hyperbola e = 1");
      Assert (A64.Hyperbolic_From_True (3.2, 1.5).Err.Kind = No_Value, "beyond pi");
      Assert (A64.Hyperbolic_From_True (2.31, 1.5).Err.Kind = No_Value, "beyond asymptote");
      Assert (A64.Mean_From_Hyperbolic (800.0, 1.5).Err.Kind = No_Value, "overflow");
   end Test_Domains;

   overriding procedure Register_Tests (T : in out Test_Case) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Test_Replay_F64'Access, "Anomaly replay f64");
      Register_Routine (T, Test_Replay_F32'Access, "Anomaly replay f32");
      Register_Routine (T, Test_Circle'Access, "Circle is the identity");
      Register_Routine (T, Test_Round_Trips'Access, "Round trips keep the turns");
      Register_Routine (T, Test_Series'Access, "Series join the closed forms");
      Register_Routine (T, Test_Near_Parabola'Access, "Relative accuracy near the parabola");
      Register_Routine (T, Test_Domains'Access, "Domains");
   end Register_Tests;

   overriding function Name (T : Test_Case) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Ricemath_Orbit.Anomaly");
   end Name;

end Ricemath_Orbit_Anomaly_Tests;
