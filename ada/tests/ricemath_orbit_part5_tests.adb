with Ada.Numerics;
with Propagate_Checks;
with Equinoctial_Checks, Ricemath_Orbit.Equinoctial;
with Ada.Directories;
with Ada.Numerics.Long_Elementary_Functions;
with AUnit.Assertions; use AUnit.Assertions;
with Part5_Replay;
with Ricemath_Orbit.Float_Ops;
with Ricemath_Orbit.Anomaly;
with Ricemath_Orbit.Classical;
with Ricemath_Orbit.Kepler;
with Ricemath_Orbit.Stumpff;
with Ricemath_Orbit.Types;
with Ricemath_Orbit.Vector;

package body Ricemath_Orbit_Part5_Tests is

   use type Ricemath_Orbit.Error_Kind;
   package LEF renames Ada.Numerics.Long_Elementary_Functions;

   package O64 is new Ricemath_Orbit.Float_Ops (Long_Float);
   package T64 is new Ricemath_Orbit.Types (Long_Float);
   package T32 is new Ricemath_Orbit.Types (Float);
   use type T64.Vector;
   package S64 is new Ricemath_Orbit.Stumpff (Long_Float);
   package S32 is new Ricemath_Orbit.Stumpff (Float);
   package V64 is new Ricemath_Orbit.Vector (Long_Float, T64);
   package K64 is new Ricemath_Orbit.Kepler (Long_Float);
   package K32 is new Ricemath_Orbit.Kepler (Float);
   package A64 is new Ricemath_Orbit.Anomaly (Long_Float);
   package A32 is new Ricemath_Orbit.Anomaly (Float);
   package C64 is new Ricemath_Orbit.Classical (Long_Float, T64, K64, A64);
   package C32 is new Ricemath_Orbit.Classical (Float, T32, K32, A32);
   package P64 is new Part5_Replay (Long_Float, T64, S64, C64);
   package P32 is new Part5_Replay (Float, T32, S32, C32);

   package Q64 is new Ricemath_Orbit.Equinoctial (Long_Float, T64, A64);
   package Q32 is new Ricemath_Orbit.Equinoctial (Float, T32, A32);
   package Checks64 is new Equinoctial_Checks (Long_Float, T64, Q64);
   package Checks32 is new Equinoctial_Checks (Float, T32, Q32);
   type Reals is array (Positive range <>) of Long_Float;

   Eps : constant Long_Float := 2.0 ** (-52);

   function Root return String is
     (if Ada.Directories.Exists ("tests/fixtures/values.tsv")
      then "tests/" else "../tests/");

   function Near (A, B, K : Long_Float) return Boolean is
     (abs (A - B) <= K * Eps * abs (B));

   --  Given every fixture row, when replayed in both precisions, then values
   --  meet row bounds and errors match their kinds and input names.
   procedure Test_All (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      procedure Close (X : Checks64.Reals; Y : Checks32.Reals; Floor : Long_Float) is
      begin
         for J in X'Range loop
            Assert (abs (X (J) - Long_Float (Y (J))) <= 1.0E-4 *
              Long_Float'Max (Floor, Long_Float'Max (abs X (J), abs Long_Float (Y (J)))), "precision");
         end loop;
      end Close;
   begin
      Checks64.Run (Root); Checks32.Run (Root);
      for N in 0 .. 5 loop
         declare
            S : constant T64.State := Checks64.Sample (Long_Float (N));
            Q : constant Q32.Equinoctial_Result := Q32.State_To_Equinoctial (Checks32.Sample (Float (N)), 1.0);
         begin
            Close (Checks64.Values (Q64.State_To_Equinoctial (S, 1.0).Value), Checks32.Values (Q.Value), 1.0);
            Close (Checks64.Values (S), Checks32.Values (Q32.Equinoctial_To_State (Q.Value, 1.0).Value), 1.0E-15);
         end;
      end loop;
   end Test_All;

   procedure Test_Replay_F64 (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Assert (P64.Run_All (Root & "fixtures/values.tsv") = 0, "f64 rows");
   end Test_Replay_F64;

   procedure Test_Replay_F32 (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Assert (P32.Run_All (Root & "fixtures/values_f32.tsv") = 0, "f32 rows");
   end Test_Replay_F32;

   --  Port of values_at_zero_and_series_join.
   procedure Test_Stumpff_Join (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Assert (S64.Stumpff_C2 (0.0).Value = 0.5, "c2 (0) f64");
      Assert (S32.Stumpff_C2 (0.0).Value = 0.5, "c2 (0) f32");
      Assert (Near (S64.Stumpff_C3 (0.0).Value, 1.0 / 6.0, 1.0), "c3 (0)");
      for Psi of Reals'[1.0, -1.0] loop
         declare
            S : constant Long_Float := LEF.Sqrt (abs Psi);
            C2, C3 : Long_Float;
         begin
            if Psi > 0.0 then
               C2 := (1.0 - LEF.Cos (S)) / Psi;
               C3 := (S - LEF.Sin (S)) / (Psi * S);
            else
               C2 := (LEF.Cosh (S) - 1.0) / (-Psi);
               C3 := (LEF.Sinh (S) - S) / ((-Psi) * S);
            end if;
            Assert (Near (S64.Series (Psi, 2), C2, 8.0), "series c2");
            Assert (Near (S64.Series (Psi, 3), C3, 16.0), "series c3");
         end;
      end loop;
   end Test_Stumpff_Join;

   --  Port of identity_and_large_negative_psi.
   procedure Test_Stumpff_Large (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Big : constant S64.Result := S64.Stumpff_C3 (-715.0 * 715.0);
   begin
      Assert (Near (S64.Stumpff_C2 (9.0).Value,
                    (1.0 - LEF.Cos (3.0)) / 9.0, 8.0), "c2 identity");
      Assert (Near (S64.Stumpff_C3 (9.0).Value,
                    (3.0 - LEF.Sin (3.0)) / 27.0, 8.0), "c3 identity");
      Assert (Big.Ok and then Big.Value > 1.0E300, "c3 above the sinh range");
      Assert (S64.Stumpff_C2 (-1.0E7).Err.Kind = Ricemath_Orbit.No_Value,
              "c2 overflow");
      Assert (S32.Stumpff_C3 (-1.0E7).Err.Kind = Ricemath_Orbit.No_Value,
              "c3 overflow f32");
      Assert (S64.Stumpff_C2 (O64.Infinity).Err.Kind
              = Ricemath_Orbit.Invalid_Input, "psi infinite");
   end Test_Stumpff_Large;

   --  Port of c3_large_neighbours_have_the_exp_ratio and
   --  c3_large_corrects_a_shifted_root.
   procedure Test_C3_Large (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Worst : Long_Float := 0.0;
   begin
      for K in 0 .. 39 loop
         declare
            Kf : constant Long_Float := Long_Float (K);
            X2 : constant Long_Float := 506_000.0 + 613.37 * Kf;
            X1 : constant Long_Float := X2 + 517.0 + 0.193 * Kf;
            T1 : constant Long_Float := LEF.Sqrt (X1);
            T2 : constant Long_Float := LEF.Sqrt (X2);
            Q  : constant Long_Float := X2 / X1;
            Ratio : constant Long_Float :=
              LEF.Exp ((X1 - X2) / (T1 + T2)) * (Q * LEF.Sqrt (Q));
            Got : constant Long_Float :=
              S64.Stumpff_C3 (-X1).Value / S64.Stumpff_C3 (-X2).Value;
         begin
            Worst := Long_Float'Max (Worst, abs (Got / Ratio - 1.0) / Eps);
         end;
      end loop;
      Assert (Worst <= 24.0, "exp ratio");
      for X of Reals'[510_000.0, 520_000.0, 530_000.0] loop
         declare
            S    : constant Long_Float := LEF.Sqrt (X);
            Good : constant Long_Float := S64.C3_Large (X, S);
         begin
            for D of Reals'[1.0 / 1024.0, -1.0 / 1024.0] loop
               Assert (abs (S64.C3_Large (X, S + D) / Good - 1.0) <= 1.2E-6,
                       "shifted root");
            end loop;
         end;
      end loop;
   end Test_C3_Large;

   --  Port of arithmetic and norm_scales.
   procedure Test_Vector (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);

      A : constant T64.Vector := [1.0, 2.0, 3.0];
      B : constant T64.Vector := [4.0, -5.0, 6.0];
      Big   : constant Long_Float := V64.Norm ([3.0E300, 4.0E300, 0.0]);
      Small : constant Long_Float := V64.Norm ([3.0E-200, 0.0, 4.0E-200]);
      Nan   : constant Long_Float := O64.NaN;
   begin
      Assert (V64.Add (A, B) = [5.0, -3.0, 9.0], "add");
      Assert (V64.Sub (A, B) = [-3.0, 7.0, -3.0], "sub");
      Assert (V64.Scale (2.0, A) = [2.0, 4.0, 6.0], "scale");
      Assert (V64.Dot (A, B) = 12.0, "dot");
      Assert (V64.Cross (A, B) = [27.0, 6.0, -13.0], "cross");
      Assert (V64.Cross ([1.0, 0.0, 0.0], [0.0, 1.0, 0.0]) = [0.0, 0.0, 1.0],
              "cross unit");
      Assert (V64.Norm ([3.0, 4.0, 12.0]) = 13.0, "norm");
      Assert (V64.Norm ([0.0, 0.0, 0.0]) = 0.0, "norm zero");
      Assert (abs (Big - 5.0E300) <= 4.0 * Eps * 5.0E300, "norm large");
      Assert (abs (Small - 5.0E-200) <= 4.0 * Eps * 5.0E-200, "norm small");
      Assert (V64.Norm ([Nan, 1.0, O64.Infinity]) /= 0.0
              and then not (V64.Norm ([Nan, 1.0, 0.0]) = V64.Norm ([Nan, 1.0, 0.0])),
              "norm NaN");
      Assert (V64.Norm ([1.0, -O64.Infinity, 0.0]) > Long_Float'Last,
              "norm infinite");
   end Test_Vector;

   --  F6: an exactly retrograde orbit gives i not above the real pi, and it converts back.
   procedure Test_Retrograde_Inclination (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      D32 : constant C32.Classical_Result := C32.Delaunay_To_Classical
        ((Big_L => 1.0, Big_G => 1.0, Big_H => -1.0, L => 0.5, G => 1.0, H => 2.0), 1.0);
      S32 : constant C32.Classical_Result :=
        C32.State_To_Classical ((R => [1.0, 0.0, 0.0], V => [0.0, -1.0, 0.0]), 1.0);
      D64 : constant C64.Classical_Result := C64.Delaunay_To_Classical
        ((Big_L => 1.0, Big_G => 1.0, Big_H => -1.0, L => 0.5, G => 1.0, H => 2.0), 1.0);
   begin
      Assert (D32.Ok and then Long_Float (D32.Value.I) <= Ada.Numerics.Pi, "f32 delaunay i");
      Assert (C32.Classical_To_State (D32.Value, 1.0).Ok, "f32 delaunay back");
      Assert (S32.Ok and then Long_Float (S32.Value.I) <= Ada.Numerics.Pi, "f32 state i");
      Assert (C32.Classical_To_State (S32.Value, 1.0).Ok, "f32 state back");
      Assert (D64.Ok and then D64.Value.I <= Ada.Numerics.Pi, "f64 delaunay i");
      Assert (C64.Classical_To_State (D64.Value, 1.0).Ok, "f64 delaunay back");
   end Test_Retrograde_Inclination;

   --  The unit circle is exact; a general state round-trips.
   procedure Test_Classical (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Unit : constant C64.State_Result :=
        C64.Classical_To_State ((P => 1.0, others => 0.0), 1.0);
      Back : constant C64.Classical_Result :=
        C64.State_To_Classical ((R => [1.0, 0.0, 0.0], V => [0.0, 1.0, 0.0]), 1.0);
      Elem : constant T64.Classical :=
        (P => 9000.0, E => 0.3, I => 0.9, Raan => 1.1, Argp => 2.0, Nu => 0.7);
      State : constant C64.State_Result :=
        C64.Classical_To_State (Elem, 398_600.4418);
      Round : C64.Classical_Result;
   begin
      Assert (Unit.Ok and then Unit.Value.R = [1.0, 0.0, 0.0]
              and then Unit.Value.V = [0.0, 1.0, 0.0], "unit circle state");
      Assert (Back.Ok and then Back.Value.P = 1.0 and then Back.Value.E = 0.0
              and then Back.Value.Nu = 0.0, "unit circle elements");
      Assert (State.Ok, "state");
      Round := C64.State_To_Classical (State.Value, 398_600.4418);
      Assert (Round.Ok and then abs (Round.Value.P - 9000.0) <= 1.0E-8
              and then abs (Round.Value.E - 0.3) <= 1.0E-12
              and then abs (Round.Value.Nu - 0.7) <= 1.0E-12
              and then abs (Round.Value.Raan - 1.1) <= 1.0E-12, "round trip");
   end Test_Classical;

   procedure Test_Classical_Errors
     (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
      Zero : constant T64.State := (R => [0.0, 0.0, 0.0], V => [0.0, 1.0, 0.0]);
      Line : constant T64.State := (R => [1.0, 0.0, 0.0], V => [1.0, 0.0, 0.0]);
      E1   : constant C64.State_Result :=
        C64.Classical_To_State ((P => 1.0, E => 1.0, Nu => 3.2, others => 0.0), 1.0);
      E2   : constant C64.State_Result :=
        C64.Classical_To_State ((P => 1.0, I => 3.2, others => 0.0), 1.0);
   begin
      Assert (not E1.Ok and then E1.Err.Kind = Ricemath_Orbit.No_Value,
              "asymptote");
      Assert (not E2.Ok and then Ricemath_Orbit.Image (E2.Err.Name) = "i",
              "inclination");
      Assert (Ricemath_Orbit.Image
                (C64.State_To_Classical (Zero, 1.0).Err.Name) = "r", "zero r");
      Assert (C64.State_To_Classical (Line, 1.0).Err.Kind
              = Ricemath_Orbit.No_Value, "straight line");
      Assert (Ricemath_Orbit.Image
                (C64.State_To_Classical (Line, 0.0).Err.Name) = "mu", "mu");
   end Test_Classical_Errors;

   procedure Test_Delaunay_And_Conic
     (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
      Elem : constant T64.Classical :=
        (P => 1.0, E => 0.0, I => 0.0, Raan => 0.0, Argp => 0.0, Nu => 0.5);
      D : constant C64.Delaunay_Result := C64.Classical_To_Delaunay (Elem, 1.0);
      Bad : constant C64.Delaunay_Result :=
        C64.Classical_To_Delaunay ((P => 1.0, E => 1.0, others => 0.0), 1.0);
      C : constant C64.Classical_Result :=
        C64.Delaunay_To_Classical
          ((Big_L => 1.0, Big_G => 1.0, Big_H => 1.0, L => 0.5,
            G => 0.0, H => 0.0), 1.0);
   begin
      Assert (D.Ok and then D.Value.Big_L = 1.0 and then D.Value.L = 0.5,
              "delaunay");
      Assert (not Bad.Ok and then Ricemath_Orbit.Image (Bad.Err.Name) = "e",
              "delaunay e");
      Assert (C.Ok and then C.Value.P = 1.0 and then C.Value.Nu = 0.5,
              "delaunay inverse");
      Assert (C64.Flight_Path_Angle (0.5, 0.0).Value = 0.0, "flight path");
      Assert (C64.Radius_At_True (2.0, 0.0, 0.5).Value = 2.0, "radius");
      Assert (C64.Speed_At_True (1.0, 0.0, 0.5, 4.0).Value = 2.0, "speed");
      Assert (C64.True_At_Radius (2.0, 1.0, 1.0).Value = 0.0, "true at radius");
      Assert (C64.True_At_Radius (2.0, 0.0, 1.0).Err.Kind
              = Ricemath_Orbit.No_Value, "circle");
      Assert (C64.Radius_At_True (1.0, 1.0, 3.14159265358979).Err.Kind
              = Ricemath_Orbit.No_Value, "asymptote");
   end Test_Delaunay_And_Conic;

   overriding procedure Register_Tests (T : in out Test_Case) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Propagate_Checks'Access, "Propagation fixtures and properties f64/f32");
      Register_Routine (T, Test_All'Access, "Equinoctial fixtures, properties and precision");
      Register_Routine (T, Test_Replay_F64'Access, "Stumpff, classical replay f64");
      Register_Routine (T, Test_Replay_F32'Access, "Stumpff, classical replay f32");
      Register_Routine (T, Test_Stumpff_Join'Access, "Stumpff values at zero and join");
      Register_Routine (T, Test_Stumpff_Large'Access, "Stumpff identity and large psi");
      Register_Routine (T, Test_C3_Large'Access, "Stumpff c3 large");
      Register_Routine (T, Test_Vector'Access, "Vector arithmetic and norm");
      Register_Routine (T, Test_Classical'Access, "Classical round trip");
      Register_Routine (T, Test_Retrograde_Inclination'Access, "Retrograde inclination in range");
      Register_Routine (T, Test_Classical_Errors'Access, "Classical errors");
      Register_Routine (T, Test_Delaunay_And_Conic'Access, "Delaunay and conic point");
   end Register_Tests;

   overriding function Name (T : Test_Case) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Ricemath_Orbit.Stumpff, Vector, Classical");
   end Name;

end Ricemath_Orbit_Part5_Tests;
