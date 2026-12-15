with Ada.Strings.Fixed;
with AUnit.Assertions; use AUnit.Assertions;
with Fixture_Reader; use Fixture_Reader;
with Replay;
with Ricemath_Orbit.Float_Ops;
with Ricemath_Orbit.Vector;
package body Lambert_Checks is
   use Ricemath_Orbit;
   package O is new Ricemath_Orbit.Float_Ops (Real);
   package V is new Ricemath_Orbit.Vector (Real, Ty);
   package R is new Replay (Real);
   use type Ty.Direction;
   function Pick (Z : Ty.Lambert; F : String) return Real is
     (if F = "v1_x" then Z.V1 (1) elsif F = "v1_y" then Z.V1 (2)
      elsif F = "v1_z" then Z.V1 (3) elsif F = "v2_x" then Z.V2 (1)
      elsif F = "v2_y" then Z.V2 (2) else Z.V2 (3));
   function Call (Opt, Field : String; Args : R.Real_Vectors.Vector) return R.Outcome is
      function P (I : Positive) return Real is (Args.Element (I));
      Z : constant L.Lambert_Result := L.Lambert
        ([P (1), P (2), P (3)], [P (4), P (5), P (6)], P (7), P (8),
         (if Opt = "prograde" then Ty.Prograde else Ty.Retrograde));
   begin
      return (if Z.Ok then (Ok => True, Value => Pick (Z.Value, Field))
              else (Ok => False, Err => Z.Err));
   end Call;
   function Number (S : String) return Long_Float is
      Present : Boolean;
   begin
      return Parse (S, Present);
   end Number;
   function Vec (S : String) return Ty.Vector is
      A : Ty.Vector; Start : Positive := S'First; J : Positive := 1;
   begin
      for I in S'Range loop
         if S (I) = ',' then
            A (J) := Real (Number (S (Start .. I - 1))); J := J + 1; Start := I + 1;
         end if;
      end loop;
      A (J) := Real (Number (S (Start .. S'Last))); return A;
   end Vec;
   --  Given all generated rows, when either precision runs, then O/X bounds
   --  and error kinds and names agree. Counts ensure no row is skipped.
   procedure Fixtures (Root : String) is
      Suffix : constant String := (if Real'Digits <= 6 then "_f32" else "");
      Z : constant R.Report := R.Run
        (Root & "fixtures/values" & Suffix & ".tsv", "lambert", Call'Access);
      procedure Extra (Name : String; Count, Errors : Natural) is
         Tab : constant Table := Read (Root & "data/" & Name & Suffix & ".tsv");
         N, E : Natural := 0;
      begin
         for Row of Tab.Rows loop
            declare
               F : constant String := Field (Row, 1); Variant : constant String := Field (Row, 2);
               A : constant Ty.Vector := Vec (Field (Row, 3)); B : constant Ty.Vector := Vec (Field (Row, 4));
               Mu : constant Real := Real (Number (Field (Row, 6)));
               D : constant Ty.Direction := (if Field (Row, 7) = "prograde" then Ty.Prograde else Ty.Retrograde);
               Want : constant String := Field (Row, 10);
               Y : Real := 0.0; Good : Boolean; Err : Ricemath_Orbit.Error;
            begin
               if F = "lambert_multi" then
                  declare
                     X : constant L.Lambert_Result := L.Lambert_Multi (A, B, Real (Number (Field (Row, 5))), Mu, D,
                       L.Revolution_Count'Value (Field (Row, 8)), Field (Row, 9) = "1");
                     Slash : constant Natural := Ada.Strings.Fixed.Index (Variant, "/");
                  begin
                     Good := X.Ok; if Good then Y := Pick (X.Value, Variant (Slash + 1 .. Variant'Last)); else Err := X.Err; end if;
                  end;
               elsif F = "lambert_min_energy" then
                  declare X : constant L.Minimum_Result := L.Lambert_Min_Energy (A, B, Mu, D); begin
                     Good := X.Ok; if Good then Y := (if Variant = "a_m" then X.Axis else X.Time); else Err := X.Err; end if;
                  end;
               else
                  declare X : constant L.Result := L.Lambert_Parabolic_Time (A, B, Mu, D); begin
                     Good := X.Ok; if Good then Y := X.Value; else Err := X.Err; end if;
                  end;
               end if;
               N := N + 1;
               if Want /= "-" then
                  E := E + 1;
                  Assert (not Good and then (if Want = "NoValue" then Err.Kind = No_Value
                    else Err.Kind = Invalid_Input and then Image (Err.Name) = Want), F & " error " & Want);
               else
                  declare
                     Oracle : constant Long_Float := Number (Field (Row, 11));
                     Scale : constant Long_Float := Number (Field (Row, 12));
                     Bound : constant Long_Float := Number (Field (Row, 13)) * Long_Float (O.Epsilon) * Scale;
                  begin
                     Assert (Good, F & " unexpected error");
                     Assert (abs (Long_Float (Y) - Oracle) <= Bound, F & " O row" & Natural'Image (N));
                     Assert (abs (Long_Float (Y) - Number (Field (Row, 14))) <= Bound + abs (Number (Field (Row, 14)) - Oracle), F & " X");
                  end;
               end if;
            end;
         end loop;
         Assert (N = Count and E = Errors, Name & " counts");
      end Extra;
   begin
      Assert (Z.Failures = 0, Z.First_Failure);
      Assert (Z.Rows = 164 and Z.Error_Rows = 32, "lambert counts");
      Extra ("lambert_multi", 1224, 72); Extra ("lambert_bounds", 174, 30);
   end Fixtures;
   type Reals is array (Positive range <>) of Real;
   --  Given transfer velocities, when invariants are evaluated at both ends,
   --  then angular momentum and energy agree, including hyperbolic transfers.
   procedure Properties is
      Tol : constant Real := (if Real'Digits <= 6 then 1.0E-3 else 1.0E-11);
      R1 : constant Ty.Vector := [1.0, 0.0, 0.0];
      R2 : Ty.Vector; Tof, E1, E2 : Real;
      Z, Reversed, Long_Way : L.Lambert_Result;
      Pi : constant Real := Real (Long_Float'(3.141592653589793));
      function Energy (Velocity, Position : Ty.Vector) return Real is
        (V.Dot (Velocity, Velocity) / 2.0 - 1.0 / V.Norm (Position));
   begin
      for Case_No in 1 .. 6 loop
         Tof := 2.0;
         if Case_No <= 4 then
            declare
               Degrees : constant Reals := [90.0, 135.0, 179.0, 30.0];
               Angle : constant Real := Degrees (Case_No) * Pi / 180.0;
            begin R2 := [O.Cos (Angle), O.Sin (Angle), 0.0]; end;
         elsif Case_No = 5 then R2 := [0.0, 1.0, 1.0]; Tof := 3.0;
         else R2 := [0.0, 2.0, 0.0]; Tof := 1.0 / 10.0;
         end if;
         for D in Ty.Direction loop
            Z := L.Lambert (R1, R2, Tof, 1.0, D);
            Assert (Z.Ok, "property solver");
            Assert (V.Norm (V.Sub (V.Cross (R1, Z.Value.V1), V.Cross (R2, Z.Value.V2)))
              <= Tol * V.Norm (V.Cross (R1, Z.Value.V1)), "angular momentum");
            E1 := Energy (Z.Value.V1, R1); E2 := Energy (Z.Value.V2, R2);
            Assert (abs (E1 - E2) <= Tol * O.F_Max (abs E1, abs E2), "energy");
            if Tof < 1.0 then Assert (E1 > 0.0, "hyperbolic"); end if;
         end loop;
      end loop;
      R2 := [0.0, 1.0, 0.0];
      Z := L.Lambert (R1, R2, Pi / 2.0, 1.0, Ty.Prograde);
      Assert (Z.Ok and then V.Norm (V.Sub (Z.Value.V1, R2)) < Tol
        and then V.Norm (V.Sub (Z.Value.V2, [-1.0, 0.0, 0.0])) < Tol, "quarter circle");
      Long_Way := L.Lambert (R1, R2, Pi / 2.0, 1.0, Ty.Retrograde);
      Assert (Long_Way.Ok and then Long_Way.Value.V1 (2) < 0.0, "long way");
      Reversed := L.Lambert (R2, R1, Pi / 2.0, 1.0, Ty.Retrograde);
      Assert (Reversed.Ok and then V.Norm (V.Add (Reversed.Value.V1, Z.Value.V2)) < Tol
        and then V.Norm (V.Add (Reversed.Value.V2, Z.Value.V1)) < Tol, "reversal");
      for D in Ty.Direction loop
         declare
            M : constant L.Minimum_Result := L.Lambert_Min_Energy (R1, R2, 1.0, D);
            P : constant L.Result := L.Lambert_Parabolic_Time (R1, R2, 1.0, D);
         begin
            Assert (M.Ok and then P.Ok and then M.Axis > 0.0 and then M.Time > P.Value
              and then P.Value > 0.0, "bounds order");
            Z := L.Lambert (R1, R2, M.Time, 1.0, D);
            Assert (Z.Ok and then abs (Energy (Z.Value.V1, R1) + 1.0 / (2.0 * M.Axis))
              <= 256.0 * O.Epsilon, "minimum energy");
            for Percent of Reals'[101.0, 99.0] loop
               Z := L.Lambert (R1, R2, P.Value * Percent / 100.0, 1.0, D);
               Assert (Z.Ok and then (Energy (Z.Value.V1, R1) < 0.0) = (Percent > 100.0), "parabolic threshold");
            end loop;
         end;
      end loop;
   end Properties;
   --  Given cancellation geometries, when an independent RK4 integrator
   --  advances the initial velocity, then both final position and velocity agree.
   procedure Integration is
      type State is array (1 .. 6) of Real;
      function Derivative (X : State) return State is
         Radius : constant Real := O.Sqrt (X (1) * X (1) + X (2) * X (2) + X (3) * X (3));
         Factor : constant Real := -1.0 / (Radius * Radius * Radius);
      begin return [X (4), X (5), X (6), Factor * X (1), Factor * X (2), Factor * X (3)]; end Derivative;
      procedure Endpoint (R2 : Ty.Vector; Tof : Real; D : Ty.Direction) is
         Z : constant L.Lambert_Result := L.Lambert ([1.0, 0.0, 0.0], R2, Tof, 1.0, D);
         X, Temp, K1, K2, K3, K4 : State;
         Dt : constant Real := Tof / 2048.0;
      begin
         Assert (Z.Ok, "integration solver");
         X := [1.0, 0.0, 0.0, Z.Value.V1 (1), Z.Value.V1 (2), Z.Value.V1 (3)];
         for Step in 1 .. 2048 loop
            K1 := Derivative (X);
            for J in X'Range loop Temp (J) := X (J) + Dt * K1 (J) / 2.0; end loop;
            K2 := Derivative (Temp);
            for J in X'Range loop Temp (J) := X (J) + Dt * K2 (J) / 2.0; end loop;
            K3 := Derivative (Temp);
            for J in X'Range loop Temp (J) := X (J) + Dt * K3 (J); end loop;
            K4 := Derivative (Temp);
            for J in X'Range loop X (J) := X (J) + Dt * (K1 (J) + 2.0 * K2 (J) + 2.0 * K3 (J) + K4 (J)) / 6.0; end loop;
         end loop;
         Assert (V.Norm (V.Sub ([X (1), X (2), X (3)], R2)) < 2.0E-11, "integrated position");
         Assert (V.Norm (V.Sub ([X (4), X (5), X (6)], Z.Value.V2)) < 2.0E-11 * V.Norm (Z.Value.V2), "integrated velocity");
      end Endpoint;
   begin
      if Real'Digits <= 6 then return; end if;
      for Gap of Reals'[1.0E-4, 1.0E-6, 1.0E-8] loop
         for D in Ty.Direction loop Endpoint ([-O.Cos (Gap), O.Sin (Gap), 0.0], 3.0, D); end loop;
      end loop;
      for Angle of Reals'[0.02, 0.002] loop
         for Tof of Reals'[Angle, Angle / 100.0] loop
            Endpoint ([O.Cos (Angle), O.Sin (Angle), 0.0], Tof, Ty.Prograde);
         end loop;
      end loop;
   end Integration;
   --  Given invalid inputs, when any branch runs, then the first invalid
   --  argument wins, before geometry and iteration errors.
   procedure Domains is
      A : constant Ty.Vector := [1.0, 0.0, 0.0]; B : constant Ty.Vector := [0.0, 1.0, 0.0];
      Z : L.Lambert_Result;
      procedure Invalid (X : L.Lambert_Result; Name : String) is
      begin
         Assert (not X.Ok and then X.Err.Kind = Invalid_Input and then Image (X.Err.Name) = Name, "input order " & Name);
      end Invalid;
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
            Z := L.Lambert_Multi (A, A, 1.0, 1.0, Ty.Prograde, N, Right);
            Assert (not Z.Ok and then Z.Err.Kind = No_Value, "collinear");
         end loop;
      end loop;
      if Real'Digits <= 6 then
         Z := L.Lambert_Multi (A, B, 1.0, 1.0, Ty.Prograde, L.Revolution_Count'Last, False);
         Assert (not Z.Ok and then Z.Err.Kind = No_Value, "unrepresentable revolutions");
      end if;
   end Domains;
   procedure Run (Root : String) is
   begin
      Fixtures (Root); Properties; Integration; Domains;
   end Run;
end Lambert_Checks;
