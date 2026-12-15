with Ada.Strings.Fixed;
with AUnit.Assertions; use AUnit.Assertions;
with Fixture_Reader; use Fixture_Reader;
with Replay, Ricemath_Orbit.Float_Ops, Ricemath_Orbit.Vector;
with Ada.Directories;
with AUnit.Assertions;
with Ricemath_Orbit.Float_Ops;
with Ricemath_Orbit.Types;
with Ricemath_Orbit.Lambert;
package body Ricemath_Orbit_Lambert_Tests is
   generic type Real is digits <>;
      with package Ty is new Ricemath_Orbit.Types (Real);
      with package L is new Ricemath_Orbit.Lambert (Real, Ty);
   package Lambert_Checks is procedure Run (Root : String); end Lambert_Checks;
   package body Lambert_Checks is
   use Ricemath_Orbit; package O is new Ricemath_Orbit.Float_Ops (Real);
   package V is new Ricemath_Orbit.Vector (Real, Ty); package R is new Replay (Real);
   type Reals is array (Positive range <>) of Real;
   function Pick (Z : Ty.Lambert; F : String) return Real is
     (if F = "v1_x" then Z.V1 (1) elsif F = "v1_y" then Z.V1 (2) elsif F = "v1_z" then Z.V1 (3)
      elsif F = "v2_x" then Z.V2 (1) elsif F = "v2_y" then Z.V2 (2) else Z.V2 (3));
   function Call (Opt, Field : String; Args : R.Real_Vectors.Vector) return R.Outcome is
      function P (I : Positive) return Real is (Args.Element (I));
      Z : constant L.Lambert_Result := L.Lambert ([P (1), P (2), P (3)], [P (4), P (5), P (6)], P (7), P (8),
        (if Opt = "prograde" then Ty.Prograde else Ty.Retrograde));
   begin return (if Z.Ok then (True, Pick (Z.Value, Field)) else (False, Z.Err)); end Call;
   function Number (S : String) return Long_Float is Present : Boolean;
   begin return Parse (S, Present); end Number;
   function Vec (S : String) return Ty.Vector is A : Ty.Vector; Start : Positive := S'First; J : Positive := 1;
   begin
      for I in S'Range loop
         if S (I) = ',' then A (J) := Real (Number (S (Start .. I - 1))); J := J + 1; Start := I + 1; end if;
      end loop;
      A (J) := Real (Number (S (Start .. S'Last))); return A;
   end Vec;
   --  Given every generated row, when both precisions run, then O/X bounds and error kind/name agree.
   procedure Fixtures (Root : String) is
      Suffix : constant String := (if Real'Digits <= 6 then "_f32" else "");
      Report : R.Report := R.Run (Root & "fixtures/values" & Suffix & ".tsv", "lambert", Call'Access);
      procedure Extra (Name : String; Count, Errors : Natural) is
         Tab : constant Table := Read (Root & "data/" & Name & Suffix & ".tsv"); Got : R.Outcome;
      begin
         Report := (others => <>);
         for Row of Tab.Rows loop
            declare
               F : constant String := Field (Row, 1); Variant : constant String := Field (Row, 2);
               A : constant Ty.Vector := Vec (Field (Row, 3)); B : constant Ty.Vector := Vec (Field (Row, 4));
               Mu : constant Real := Real (Number (Field (Row, 6)));
               D : constant Ty.Direction := (if Field (Row, 7) = "prograde" then Ty.Prograde else Ty.Retrograde);
            begin
               if F = "lambert_multi" then
                  declare
                     Z : constant L.Lambert_Result := L.Lambert_Multi (A, B, Real (Number (Field (Row, 5))), Mu, D,
                       L.Revolution_Count'Value (Field (Row, 8)), Field (Row, 9) = "1");
                     Slash : constant Natural := Ada.Strings.Fixed.Index (Variant, "/");
                  begin Got := (if Z.Ok then (True, Pick (Z.Value, Variant (Slash + 1 .. Variant'Last))) else (False, Z.Err)); end;
               elsif F = "lambert_min_energy" then
                  declare Z : constant L.Minimum_Result := L.Lambert_Min_Energy (A, B, Mu, D);
                  begin Got := (if Z.Ok then (True, (if Variant = "a_m" then Z.Axis else Z.Time)) else (False, Z.Err)); end;
               else
                  declare Z : constant L.Result := L.Lambert_Parabolic_Time (A, B, Mu, D);
                  begin Got := (if Z.Ok then (True, Z.Value) else (False, Z.Err)); end;
               end if;
               R.Check_Row (Report, Row, Tab, Got);
            end;
         end loop;
         Assert (Report.Failures = 0, Report.First_Failure); Assert (Report.Rows = Count and Report.Error_Rows = Errors, Name);
      end Extra;
   begin
      Assert (Report.Failures = 0, Report.First_Failure); Assert (Report.Rows = 164 and Report.Error_Rows = 32, "lambert counts");
      Extra ("lambert_multi", 1224, 72); Extra ("lambert_bounds", 174, 30);
   end Fixtures;
   function Energy (Velocity, Position : Ty.Vector) return Real is (V.Dot (Velocity, Velocity) / 2.0 - 1.0 / V.Norm (Position));
   --  Given short/long transfers, when tested, then invariants, reversal, circular and parabolic limits hold.
   procedure Properties is
      Tol : constant Real := (if Real'Digits <= 6 then 1.0E-3 else 1.0E-11);
      Pi : constant Real := Real (Long_Float'(3.141592653589793));
      A : constant Ty.Vector := [1.0, 0.0, 0.0]; B : Ty.Vector;
      Z, Reverse_Z : L.Lambert_Result; Tof, E1, E2 : Real;
   begin
      for Case_No in 1 .. 6 loop
         Tof := 2.0;
         if Case_No <= 4 then
            declare Degrees : constant Reals := [90.0, 135.0, 179.0, 30.0]; Angle : constant Real := Degrees (Case_No) * Pi / 180.0;
            begin B := [O.Cos (Angle), O.Sin (Angle), 0.0]; end;
         elsif Case_No = 5 then B := [0.0, 1.0, 1.0]; Tof := 3.0; else B := [0.0, 2.0, 0.0]; Tof := 1.0 / 10.0; end if;
         for D in Ty.Direction loop
            Z := L.Lambert (A, B, Tof, 1.0, D); Assert (Z.Ok, "property solver");
            Assert (V.Norm (V.Sub (V.Cross (A, Z.Value.V1), V.Cross (B, Z.Value.V2))) <= Tol * V.Norm (V.Cross (A, Z.Value.V1)), "momentum");
            E1 := Energy (Z.Value.V1, A); E2 := Energy (Z.Value.V2, B);
            Assert (abs (E1 - E2) <= Tol * O.F_Max (abs E1, abs E2), "energy"); if Tof < 1.0 then Assert (E1 > 0.0, "hyperbolic"); end if;
         end loop;
      end loop;
      B := [0.0, 1.0, 0.0]; Z := L.Lambert (A, B, Pi / 2.0, 1.0, Ty.Prograde);
      Assert (Z.Ok and then V.Norm (V.Sub (Z.Value.V1, B)) < Tol and then
        V.Norm (V.Sub (Z.Value.V2, [-1.0, 0.0, 0.0])) < Tol, "quarter circle");
      Reverse_Z := L.Lambert (B, A, Pi / 2.0, 1.0, Ty.Retrograde);
      Assert (Reverse_Z.Ok and then V.Norm (V.Add (Reverse_Z.Value.V1, Z.Value.V2)) < Tol and then
        V.Norm (V.Add (Reverse_Z.Value.V2, Z.Value.V1)) < Tol, "reversal");
      for D in Ty.Direction loop
         declare M : constant L.Minimum_Result := L.Lambert_Min_Energy (A, B, 1.0, D);
            P : constant L.Result := L.Lambert_Parabolic_Time (A, B, 1.0, D);
         begin
            Assert (M.Ok and then P.Ok and then M.Axis > 0.0 and then M.Time > P.Value and then P.Value > 0.0, "bounds order");
            Z := L.Lambert (A, B, M.Time, 1.0, D);
            Assert (Z.Ok and then abs (Energy (Z.Value.V1, A) + 1.0 / (2.0 * M.Axis)) <= 256.0 * O.Epsilon, "minimum energy");
            for Percent of Reals'[101.0, 99.0] loop
               Z := L.Lambert (A, B, P.Value * Percent / 100.0, 1.0, D);
               Assert (Z.Ok and then (Energy (Z.Value.V1, A) < 0.0) = (Percent > 100.0), "parabolic threshold");
            end loop;
         end;
      end loop;
      Z := L.Lambert (A, B, Pi / 2.0, 1.0, Ty.Retrograde); Assert (Z.Ok and then Z.Value.V1 (2) < 0.0, "long way");
   end Properties;
   --  Given cancellation cases, when independent RK4 advances them, then endpoint position and velocity agree.
   procedure Integration is
      type State is array (1 .. 6) of Real;
      function Derivative (X : State) return State is
         Radius : constant Real := O.Sqrt (X (1) * X (1) + X (2) * X (2) + X (3) * X (3));
         F : constant Real := -1.0 / (Radius * Radius * Radius);
      begin return [X (4), X (5), X (6), F * X (1), F * X (2), F * X (3)]; end Derivative;
      procedure Endpoint (B : Ty.Vector; Tof : Real; D : Ty.Direction) is
         Z : constant L.Lambert_Result := L.Lambert ([1.0, 0.0, 0.0], B, Tof, 1.0, D);
         X, Temp, K1, K2, K3, K4 : State; Dt : constant Real := Tof / 2048.0;
      begin
         Assert (Z.Ok, "integration solver"); X := [1.0, 0.0, 0.0, Z.Value.V1 (1), Z.Value.V1 (2), Z.Value.V1 (3)];
         for Step in 1 .. 2048 loop
            K1 := Derivative (X); for J in X'Range loop Temp (J) := X (J) + Dt * K1 (J) / 2.0; end loop;
            K2 := Derivative (Temp); for J in X'Range loop Temp (J) := X (J) + Dt * K2 (J) / 2.0; end loop;
            K3 := Derivative (Temp); for J in X'Range loop Temp (J) := X (J) + Dt * K3 (J); end loop; K4 := Derivative (Temp);
            for J in X'Range loop X (J) := X (J) + Dt * (K1 (J) + 2.0 * K2 (J) + 2.0 * K3 (J) + K4 (J)) / 6.0; end loop;
         end loop;
         Assert (V.Norm (V.Sub ([X (1), X (2), X (3)], B)) < 2.0E-11, "integrated position");
         Assert (V.Norm (V.Sub ([X (4), X (5), X (6)], Z.Value.V2)) < 2.0E-11 * V.Norm (Z.Value.V2), "integrated velocity");
      end Endpoint;
   begin
      if Real'Digits <= 6 then return; end if;
      for Gap of Reals'[1.0E-4, 1.0E-6, 1.0E-8] loop
         for D in Ty.Direction loop Endpoint ([-O.Cos (Gap), O.Sin (Gap), 0.0], 3.0, D); end loop;
      end loop;
      for Angle of Reals'[0.02, 0.002] loop
         for Tof of Reals'[Angle, Angle / 100.0] loop Endpoint ([O.Cos (Angle), O.Sin (Angle), 0.0], Tof, Ty.Prograde); end loop;
      end loop;
   end Integration;
   --  Given multiple invalid inputs, when any branch runs, then the first invalid argument wins.
   procedure Domains is
      A : constant Ty.Vector := [1.0, 0.0, 0.0]; B : constant Ty.Vector := [0.0, 1.0, 0.0]; Z : L.Lambert_Result;
      procedure Invalid (X : L.Lambert_Result; Name : String) is
      begin Assert (not X.Ok and then X.Err.Kind = Invalid_Input and then Image (X.Err.Name) = Name, "input order " & Name); end Invalid;
   begin
      for N in L.Revolution_Count range 0 .. 3 loop
         for Right in Boolean loop
            for Bad of Reals'[0.0, -1.0, O.NaN, O.Infinity] loop
               Invalid (L.Lambert_Multi (A, B, Bad, 1.0, Ty.Prograde, N, Right), "tof");
               Invalid (L.Lambert_Multi (A, B, 1.0, Bad, Ty.Prograde, N, Right), "mu");
            end loop;
            for Bad of Reals'[0.0, O.NaN, O.Infinity] loop
               Invalid (L.Lambert_Multi ([Bad, 0.0, 0.0], [Bad, 0.0, 0.0], 0.0, 0.0, Ty.Prograde, N, Right), "r1");
               Invalid (L.Lambert_Multi (A, [Bad, 0.0, 0.0], 0.0, 0.0, Ty.Prograde, N, Right), "r2");
            end loop;
            Z := L.Lambert_Multi (A, A, 1.0, 1.0, Ty.Prograde, N, Right); Assert (not Z.Ok and then Z.Err.Kind = No_Value, "collinear");
         end loop;
      end loop;
      if Real'Digits <= 6 then
         Z := L.Lambert_Multi (A, B, 1.0, 1.0, Ty.Prograde, L.Revolution_Count'Last, False);
         Assert (not Z.Ok and then Z.Err.Kind = No_Value, "unrepresentable revolutions");
      end if;
   end Domains;
   procedure Run (Root : String) is begin Fixtures (Root); Properties; Integration; Domains; end Run;
   end Lambert_Checks;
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
               E1, E2, N1, N2 : Long_Float := 0.0;
            begin
               for J in 1 .. 3 loop
                  E1 := E1 + (X.V1 (J) - Long_Float (Y.V1 (J))) ** 2; E2 := E2 + (X.V2 (J) - Long_Float (Y.V2 (J))) ** 2;
                  N1 := N1 + X.V1 (J) ** 2; N2 := N2 + X.V2 (J) ** 2;
               end loop;
               AUnit.Assertions.Assert (O.Sqrt (E1) <= 1.0E-3 * O.Sqrt (N1) and O.Sqrt (E2) <= 1.0E-3 * O.Sqrt (N2), "f32 agreement");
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
