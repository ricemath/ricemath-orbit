with Ada.Directories;
with Ada.Unchecked_Conversion;
with Interfaces;
with AUnit.Assertions; use AUnit.Assertions;
with AUnit.Test_Cases;
with Fixture_Reader; use Fixture_Reader;
with Replay;
with Ricemath_Orbit; use Ricemath_Orbit;
with Ricemath_Orbit.Types;
with Ricemath_Orbit.Float_Ops;
with Ricemath_Orbit.Vector;
with Ricemath_Orbit.Classical;
with Ricemath_Orbit.Kepler;
with Ricemath_Orbit.Anomaly;
with Ricemath_Orbit.Propagate;

procedure Propagate_Checks (T : in out AUnit.Test_Cases.Test_Case'Class) is
   pragma Unreferenced (T);
   generic
      type Real is digits <>;
   procedure Check;
   procedure Check is
      package Ty is new Ricemath_Orbit.Types (Real);
      package P is new Ricemath_Orbit.Propagate (Real, Ty);
      package O is new Ricemath_Orbit.Float_Ops (Real);
      package V is new Ricemath_Orbit.Vector (Real, Ty);
      package K is new Ricemath_Orbit.Kepler (Real);
      package A is new Ricemath_Orbit.Anomaly (Real);
      package C is new Ricemath_Orbit.Classical (Real, Ty, K, A);
      package R is new Replay (Real);
      type Reals is array (Positive range <>) of Real;
      Pi : constant Real := Real (Long_Float'(3.141592653589793));
      Tau : constant Real := Real (Long_Float'(6.283185307179586));
      Tol : constant Real := (if Real'Digits <= 6 then 1.0E-4 else 1.0E-12);
      Root : constant String :=
        (if Ada.Directories.Exists ("tests/fixtures/values.tsv")
         then "tests/" else "../tests/");
      Suffix : constant String := (if Real'Digits <= 6 then "_f32" else "");
      function Pick (X : Ty.State; F : String) return Real is
        (if F = "r_x" then X.R (1) elsif F = "r_y" then X.R (2)
         elsif F = "r_z" then X.R (3) elsif F = "v_x" then X.V (1)
         elsif F = "v_y" then X.V (2) else X.V (3));
      function Parts (X : Ty.Classical) return Reals is
        ([X.P, X.E, X.I, X.Raan, X.Argp, X.Nu]);
      function Call (Opt, Field : String; Args : R.Real_Vectors.Vector)
        return R.Outcome
      is
         pragma Unreferenced (Opt);
         function A (I : Positive) return Real is (Args.Element (I));
         Z : constant P.State_Result :=
           P.Propagate (([A (1), A (2), A (3)], [A (4), A (5), A (6)]),
                        A (7), A (8));
      begin
         return (if Z.Ok then (True, Pick (Z.Value, Field)) else (False, Z.Err));
      end Call;
      function Chi_Call (Opt, Field : String; Args : R.Real_Vectors.Vector)
        return R.Outcome
      is
         pragma Unreferenced (Opt, Field);
         function A (I : Positive) return Real is (Args.Element (I));
         Z : constant P.Result := P.Universal_Anomaly
           (A (1), A (2), A (3), A (4), A (5));
      begin
         return (if Z.Ok then (True, Z.Value) else (False, Z.Err));
      end Chi_Call;
      --  Given all generated rows, when both real types replay them, then
      --  counts, O/X bounds, error kinds and input names agree.
      procedure Fixtures is
         Chi : constant R.Report := R.Run
           (Root & "fixtures/values" & Suffix & ".tsv",
            "universal_anomaly", Chi_Call'Access);
         Prop : constant R.Report := R.Run
           (Root & "fixtures/values" & Suffix & ".tsv", "propagate", Call'Access);
         Tab : constant Table := Read (Root & "data/j2_propagation" & Suffix & ".tsv");
         Counts : array (1 .. 6) of Natural := [others => 0];
         Errors : Natural := 0;
         Report : R.Report;
         function Number (S : String) return Real is
            Present : Boolean;
         begin
            return Real (Parse (S, Present));
         end Number;
      begin
         Assert (Chi.Failures = 0, Chi.First_Failure);
         Assert (Prop.Failures = 0, Prop.First_Failure);
         Assert (Chi.Rows = 38 and Chi.Error_Rows = 17, "chi counts");
         Assert (Prop.Rows = 152 and Prop.Error_Rows = 26, "propagate counts");
         for Row of Tab.Rows loop
            declare
               A : Reals (1 .. 10);
               Z : P.Classical_Result;
               Names : constant array (1 .. 6) of String (1 .. 4) :=
                 ["p   ", "e   ", "i   ", "raan", "argp", "nu  "];
            begin
               for J in A'Range loop A (J) := Number (Field (Row, J + 2)); end loop;
               Z := P.Propagate_J2_Secular
                 ((A (1), A (2), A (3), A (4), A (5), A (6)),
                  A (7), A (8), A (9), A (10));
               if Field (Row, 13) /= "-" then
                  Errors := Errors + 1;
                  Assert (R.Check_Error ("InvalidInput:" & Field (Row, 13),
                          (if Z.Ok then (True, 0.0) else (False, Z.Err))), "J2 error");
               else
                  Assert (Z.Ok, "J2 fixture success");
                  Assert (Z.Value.Raan >= 0.0 and Z.Value.Raan < Tau
                          and Z.Value.Argp >= 0.0 and Z.Value.Argp < Tau
                          and Z.Value.Nu > -Pi and Z.Value.Nu <= Pi, "angle ranges");
                  for J in Counts'Range loop
                     if Field (Row, 2) = Names (J) (1 .. Field (Row, 2)'Length) then
                        Counts (J) := Counts (J) + 1;
                        R.Check_Value (Report, Row, Tab, Parts (Z.Value) (J));
                     end if;
                  end loop;
               end if;
            end;
         end loop;
         Assert (Report.Failures = 0, Report.First_Failure);
         for Count of Counts loop Assert (Count = 30, "J2 field counts"); end loop;
         Assert (Errors = 41, "J2 error counts");
      end Fixtures;
      function Energy (X : Ty.State) return Real is
        (V.Dot (X.V, X.V) * 0.5 - 1.0 / V.Norm (X.R));
      procedure Near (X, Y, Bound : Real) is
      begin Assert (abs (X - Y) <= Bound, "numeric property"); end Near;
      procedure States_Near (X, Y : Ty.State; Bound : Real) is
      begin
         for J in 1 .. 3 loop
            Near (X.R (J), Y.R (J), Bound); Near (X.V (J), Y.V (J), Bound);
         end loop;
      end States_Near;
      --  Given four conics, when time advances, then energy and angular
      --  momentum stay fixed, reversal recovers the state and time adds.
      procedure Properties is
         type Speeds is array (1 .. 4) of Ty.Vector;
         Velocities : constant Speeds :=
           [[0.0, 1.0, 0.0], [0.3, 1.1, 0.2],
            [0.0, O.Sqrt (2.0), 0.0], [0.5, 2.0, 0.1]];
         Start, Mid, Back, Got, Split, Once : Ty.State;
         H0, H : Ty.Vector;
      begin
         for Vel of Velocities loop
            Start := ([1.0, 0.0, 0.0], Vel);
            Mid := P.Propagate (Start, 2.5, 1.0).Value;
            Back := P.Propagate (Mid, -2.5, 1.0).Value;
            States_Near (Back, Start, Tol);
            Split := P.Propagate (P.Propagate (Start, 1.5, 1.0).Value, 2.0, 1.0).Value;
            Once := P.Propagate (Start, 3.5, 1.0).Value;
            States_Near (Split, Once, Tol * 10.0);
            H0 := V.Cross (Start.R, Start.V);
            for Dt of Reals'[0.1, 7.0, -3.0] loop
               Got := P.Propagate (Start, Dt, 1.0).Value;
               Near (Energy (Got), Energy (Start),
                     Tol * (if abs Energy (Start) <= Tol then 1.0
                            else abs Energy (Start)));
               H := V.Cross (Got.R, Got.V);
               for J in 1 .. 3 loop Near (H (J), H0 (J), Tol * V.Norm (H0)); end loop;
            end loop;
         end loop;
      end Properties;
      --  Given elliptic elements, when J2 is zero, then Cartesian motion
      --  agrees; signed J2 reverses, zero time wraps and edges stay in range.
      procedure Secular_Properties is
         X : Ty.Classical := (2.0, 0.0, 1.0, -1.0, Tau + 2.0, 0.5);
         Zero, Got, Back : Ty.Classical;
         A, Condition : Real;
         Left, Right : Ty.State;
         function Advance (Y : Ty.Classical; Dt, J : Real) return Ty.Classical is
           (P.Propagate_J2_Secular (Y, Dt, 1.0, J, 1.0).Value);
      begin
         for E of Reals'[0.0, 0.2, 0.8] loop
            X.E := E;
            Zero := Advance (X, 0.0, 0.001);
            Near (Zero.Raan, Tau - 1.0, 128.0 * O.Epsilon * Tau);
            Near (Zero.Argp, 2.0, 128.0 * O.Epsilon);
            Near (Zero.Nu, X.Nu, 128.0 * O.Epsilon);
            for Dt of Reals'[-50.0, -1.0, 0.1, 50.0] loop
               A := X.P / ((1.0 - E) * (1.0 + E));
               Condition := (1.0 + abs (Dt / (A * O.Sqrt (A)))) / (1.0 - E) ** 2;
               for J of Reals'[-0.001, 0.0, 0.001] loop
                  Back := Advance (Advance (X, Dt, J), -Dt, J);
                  for K in 1 .. 6 loop
                     declare D : constant Real := Parts (Back) (K) - Parts (Zero) (K);
                     begin Near (O.Atan2 (O.Sin (D), O.Cos (D)), 0.0,
                                 128.0 * O.Epsilon * Condition); end;
                  end loop;
               end loop;
               Got := Advance (X, Dt, 0.0);
               Left := C.Classical_To_State (Got, 1.0).Value;
               Right := P.Propagate (C.Classical_To_State (X, 1.0).Value, Dt, 1.0).Value;
               for K in 1 .. 3 loop
                  Near (Left.R (K), Right.R (K), 128.0 * O.Epsilon * Condition * A * (1.0 + E));
                  Near (Left.V (K), Right.V (K), 128.0 * O.Epsilon * Condition * (1.0 + E) / O.Sqrt (X.P));
               end loop;
            end loop;
         end loop;
         X := (2.0, 0.0, 1.0, Tau, -Tau, -Pi);
         Got := Advance (X, 0.0, 0.0);
         Assert (Got.Raan = 0.0 and Got.Argp = 0.0 and Got.Nu = Pi, "wrap edges");
      end Secular_Properties;
      --  Given competing invalid inputs, when called, then argument order wins.
      procedure Domains is
         Z : P.State_Result;
         Q : P.Result;
      begin
         Z := P.Propagate (([0.0, 0.0, 0.0], [O.NaN, 0.0, 0.0]), O.NaN, 0.0);
         Assert (not Z.Ok and then Image (Z.Err.Name) = "r", "zero r first");
         Z := P.Propagate (([1.0, 0.0, 0.0], [O.NaN, 0.0, 0.0]), O.NaN, 0.0);
         Assert (not Z.Ok and then Image (Z.Err.Name) = "v", "v first");
         Q := P.Universal_Anomaly (1.0, 0.0, 1.0, 1.0, 0.0);
         Assert (not Q.Ok and then Image (Q.Err.Name) = "mu", "invalid mu");
         Q := P.Universal_Anomaly (2.0, 0.0, 0.5, 3.0, 1.0);
         Near (Q.Value, 1.5, 4.0 * O.Epsilon * 1.5);
      end Domains;
   begin Fixtures; Properties; Secular_Properties; Domains; end Check;
   procedure Check64 is new Check (Long_Float);
   procedure Check32 is new Check (Float);
   package Ty is new Ricemath_Orbit.Types (Long_Float);
   package P is new Ricemath_Orbit.Propagate (Long_Float, Ty);
   function Bits is new Ada.Unchecked_Conversion (Long_Float, Interfaces.Unsigned_64);
   use type Interfaces.Unsigned_64;
   Start : constant Ty.State := ([1.0, -0.0, 0.0], [-0.0, 1.0, -0.0]);
   Got : P.State_Result;
   Q : P.Result;
begin
   Check64; Check32;
   --  Given signed zeros, when dt is zero, then every component keeps its bits.
   Got := P.Propagate (Start, 0.0, 1.0);
   Assert (Got.Ok, "zero dt success");
   for J in 1 .. 3 loop
      Assert (Bits (Got.Value.R (J)) = Bits (Start.R (J))
              and Bits (Got.Value.V (J)) = Bits (Start.V (J)), "zero dt bits");
   end loop;
   Q := P.Universal_Anomaly (1.0, 1.0E308, 0.0, 1.0, 1.0E-4);
   Assert (not Q.Ok and then Image (Q.Err.Reason) =
           "the universal anomaly scale is not finite", "rv scale overflow");
   Q := P.Universal_Anomaly (1.0, 0.0, 0.0, 1.0E308, 1.0E4);
   Assert (not Q.Ok and then Image (Q.Err.Reason) =
           "the universal anomaly scale is not finite", "target overflow");
end Propagate_Checks;
