with Ada.Directories;
with Ada.Numerics.Long_Elementary_Functions;
with AUnit.Assertions; use AUnit.Assertions;
with Orbit_Replay;
with Ricemath_Orbit.Float_Ops;
with Ricemath_Orbit.J2;
with Ricemath_Orbit.Kepler;
with Ricemath_Orbit.Maneuver;
with Ricemath_Orbit.Types;

package body Ricemath_Orbit_Part4_Tests is

   use type Ricemath_Orbit.Error_Kind;

   package T64 is new Ricemath_Orbit.Types (Long_Float);
   package T32 is new Ricemath_Orbit.Types (Float);
   package J64 is new Ricemath_Orbit.J2 (Long_Float, T64);
   package J32 is new Ricemath_Orbit.J2 (Float, T32);
   package K64 is new Ricemath_Orbit.Kepler (Long_Float);
   package K32 is new Ricemath_Orbit.Kepler (Float);
   package M64 is new Ricemath_Orbit.Maneuver (Long_Float, T64);
   package M32 is new Ricemath_Orbit.Maneuver (Float, T32);
   package P64 is new Orbit_Replay (Long_Float, T64, J64, K64, M64);
   package P32 is new Orbit_Replay (Float, T32, J32, K32, M32);

   function Root return String is
     (if Ada.Directories.Exists ("tests/fixtures/values.tsv")
      then "tests/" else "../tests/");

   procedure Test_Replay_F64 (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Assert (P64.Run_All (Root & "fixtures/values.tsv", Root & "data/", "") = 0,
              "f64 fixture rows");
   end Test_Replay_F64;

   procedure Test_Replay_F32 (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Assert (P32.Run_All (Root & "fixtures/values_f32.tsv", Root & "data/", "_f32") = 0,
              "f32 fixture rows");
   end Test_Replay_F32;

   --  Port of the Rust unit tests of newton: a line with the root Root_At,
   --  a count of the calls and the first points seen.
   Root_At : Long_Float := 1.0;
   Calls   : Natural := 0;
   Seen    : array (1 .. 3) of Long_Float := [others => 0.0];

   function Line (X : Long_Float) return Long_Float is
   begin
      Calls := Calls + 1;
      if Calls <= 3 then
         Seen (Calls) := X;
      end if;
      return X - Root_At;
   end Line;

   function One (X : Long_Float) return Long_Float is (1.0 + 0.0 * X);

   function Solve is new K64.Newton (Line, One);

   procedure Test_Newton (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Z : K64.Result;
   begin
      Root_At := 1.0; Calls := 0; Seen := [others => 0.0];
      Z := Solve (0.0, 3.0);
      Assert (Z.Ok and then Z.Value = 1.0 and then Calls = 2
              and then Seen (1) = 3.0 and then Seen (2) = 1.0, "step inside");
      Root_At := 5.0; Calls := 0;
      Z := Solve (0.0, 3.0);
      Assert (Z.Ok and then Z.Value = 3.0 and then Calls = 1, "step above");
      Root_At := 1.0; Calls := 0; Seen := [others => 0.0];
      Z := Solve (1.5, 4.0);
      Assert (Seen (1) = 4.0 and then Seen (2) = 2.75 and then Seen (3) = 2.125,
              "midpoints");
      Assert (Z.Ok and then abs (Z.Value - 1.5) <= 1.0E-12, "below the bracket");
   end Test_Newton;

   procedure Test_Errors (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      H : constant M64.Hohmann_Result := M64.Hohmann (7000.0, 42164.0, 398600.4418);
      B : constant M64.Bi_Elliptic_Result := M64.Bielliptic (7000.0, 8000.0, 42164.0, 398600.4418);
   begin
      Assert (H.Ok and then H.Transfer.Dv1 > 0.0 and then H.Transfer.Dv2 > 0.0,
              "Hohmann up");
      Assert (not B.Ok and then B.Err.Kind = Ricemath_Orbit.Invalid_Input
              and then Ricemath_Orbit.Image (B.Err.Name) = "rb", "rb below r2");
      Assert (M64.Plane_Change (1.0, 4.0).Err.Kind = Ricemath_Orbit.Invalid_Input,
              "angle above pi");
      Assert (not M64.Phasing (7000.0, 0.0, 0, 60000.0).Ok, "no revs");
      Assert (K64.Eccentric_From_Mean (1.0, 1.0).Err.Kind = Ricemath_Orbit.Invalid_Input,
              "e = 1");
      Assert (K64.Parabolic_Mean_From_True (3.2).Err.Kind = Ricemath_Orbit.No_Value,
              "beyond pi");
      Assert (not J64.J2_Rates (7000.0, 0.0, 4.0, 398600.4418, 1.08263E-3, 6378.137).Ok,
              "inclination above pi");
      Assert (J64.Sun_Synchronous_Inclination
                (7000.0, 0.0, 0.0, 398600.4418, 0.0, 6378.137).Err.Kind
              = Ricemath_Orbit.No_Value, "K is zero");
   end Test_Errors;

   procedure Test_Kepler_Round_Trip (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      E : constant Long_Float := 0.6;
      Ms : constant array (1 .. 5) of Long_Float := [-9.0, -0.5, 0.0, 1.0, 20.0];
   begin
      for M of Ms loop
         declare
            Ecc : constant K64.Result := K64.Eccentric_From_Mean (M, E);
         begin
            Assert (Ecc.Ok, "converges");
            Assert (abs (Ecc.Value - E * Ada.Numerics.Long_Elementary_Functions.Sin (Ecc.Value) - M) <= 1.0E-12,
                    "Kepler's equation holds");
         end;
      end loop;
   end Test_Kepler_Round_Trip;

   --  Check Barker's defining equation without a reference math function.
   procedure Test_Barker_Small (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      package EF renames Ada.Numerics.Long_Elementary_Functions;
      package Ops is new Ricemath_Orbit.Float_Ops (Long_Float);
      type Ms is array (Positive range <>) of Long_Float;
      D : Long_Float;
   begin
      for M of Ms'[1.0E-12, -1.0E-9, 1.0E-4] loop
         D := EF.Tan (K64.True_From_Parabolic_Mean (M).Value * 0.5);
         Assert (abs (D + D * D * D / 3.0 - M) <= 8.0 * 2.0**(-52) * abs M,
                 "small Barker residual");
      end loop;
      Assert (Long_Float'Copy_Sign
                (1.0, Ops.Asinh (-0.0)) < 0.0,
              "inverse sinh preserves negative zero");
   end Test_Barker_Small;

   overriding procedure Register_Tests (T : in out Test_Case) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Test_Replay_F64'Access, "J2, Kepler, maneuver replay f64");
      Register_Routine (T, Test_Replay_F32'Access, "J2, Kepler, maneuver replay f32");
      Register_Routine (T, Test_Barker_Small'Access, "Small Barker equation");
      Register_Routine (T, Test_Newton'Access, "Newton steps");
      Register_Routine (T, Test_Errors'Access, "Error values");
      Register_Routine (T, Test_Kepler_Round_Trip'Access, "Kepler equation holds");
   end Register_Tests;

   overriding function Name (T : Test_Case) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Ricemath_Orbit.J2, Kepler, Maneuver");
   end Name;

end Ricemath_Orbit_Part4_Tests;
