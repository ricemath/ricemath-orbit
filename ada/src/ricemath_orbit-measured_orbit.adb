with Ada.Numerics;
with Ricemath_Orbit.Float_Ops;
with Ricemath_Orbit.Stumpff;

package body Ricemath_Orbit.Measured_Orbit with SPARK_Mode => Off is

   package Ops is new Ricemath_Orbit.Float_Ops (Real);
   package St is new Ricemath_Orbit.Stumpff (Real);

   Pi : constant Real := Real (Ada.Numerics.Pi);

   --  Derivatives are written here from the mathematics, not taken from C.

   subtype Range_Kind is Natural range 0 .. 3;
   Free    : constant Range_Kind := 0;  --  no limit
   Non_Neg : constant Range_Kind := 1;  --  x >= 0
   Unit_E  : constant Range_Kind := 2;  --  0 <= x < 1
   Angle_P : constant Range_Kind := 3;  --  0 <= x <= pi

   procedure Add
     (S : in out U.Input_Set; Name : String; M : Measured;
      Kind : Range_Kind := Free)
   is
      N : constant Positive := S.Count + 1;
   begin
      S.Count := N;
      S.Names (N) := To_Text (Name);
      S.Values (N) := M.Value;
      S.Std_Dev (N) := M.Std_Dev;
      case Kind is
         when 1 =>
            S.Ranges (N) := (Lo => 0.0, Hi => 0.0, Has_Lo => True,
                             Has_Hi => False);
         when 2 =>
            S.Ranges (N) := (Lo => 0.0, Hi => 1.0, Has_Lo => True,
                             Has_Hi => True);
         when 3 =>
            S.Ranges (N) := (Lo => 0.0, Hi => Pi, Has_Lo => True,
                             Has_Hi => True);
         when others =>
            null;
      end case;
   end Add;

   function Start (Corr : U.Correlation) return U.Input_Set is
     (Count => 0, Names => [others => <>], Values => [others => 0.0],
      Std_Dev => [others => 0.0], Ranges => [others => <>], Corr => Corr);

   --  Checked first without ranges (bad std_dev wins), then the plain call,
   --  then with ranges (near_limit note).
   function Finish
     (S : U.Input_Set; Ok : Boolean; Err : Ricemath_Orbit.Error;
      Plain : Real; G : U.Gradient; Pole : Boolean := False)
      return U.Propagated
   is
      C : constant U.Propagated := U.Check (S);
   begin
      if not Ok then
         return (Ok => False, Err => Err);
      end if;
      if not C.Ok then
         return C;
      end if;
      if Pole then
         return (Ok => True,
                 Item => U.Unavailable_Output ("corner"),
                 Grad => [others => 0.0], Count => S.Count);
      end if;
      return U.Make (Plain, G, S, U.Note_Of (C.Item));
   end Finish;

   function Plain_Err return Ricemath_Orbit.Error is
     (Kind => No_Value, Reason => To_Text (""));

   function Eccentric_From_Mean
     (Mean_Anomaly, E : Measured; Corr : U.Correlation := U.Identity)
      return U.Propagated
   is
      S : U.Input_Set := Start (Corr);
   begin
      Add (S, "mean_anomaly", Mean_Anomaly);
      Add (S, "e", E, Unit_E);
      declare
         P : constant K.Result :=
           K.Eccentric_From_Mean (Mean_Anomaly.Value, E.Value);
         Ec : constant Real := (if P.Ok then P.Value else 0.0);
         D  : constant Real := 1.0 - E.Value * Ops.Cos (Ec);
      begin
         if not P.Ok then
            return Finish (S, False, P.Err, 0.0, [others => 0.0]);
         end if;
         return Finish (S, True, Plain_Err, P.Value,
                        [1 => 1.0 / D, 2 => Ops.Sin (Ec) / D,
                         others => 0.0]);
      end;
   end Eccentric_From_Mean;

   function Hyperbolic_From_Mean
     (Mean_Anomaly, E : Measured; Corr : U.Correlation := U.Identity)
      return U.Propagated
   is
      S : U.Input_Set := Start (Corr);
   begin
      Add (S, "mean_anomaly", Mean_Anomaly);
      Add (S, "e", E);
      S.Ranges (2) := (Lo => 1.0, Hi => 0.0, Has_Lo => True, Has_Hi => False);
      declare
         P : constant K.Result :=
           K.Hyperbolic_From_Mean (Mean_Anomaly.Value, E.Value);
         H : constant Real := (if P.Ok then P.Value else 0.0);
         D : constant Real := E.Value * Ops.Cosh (H) - 1.0;
      begin
         if not P.Ok then
            return Finish (S, False, P.Err, 0.0, [others => 0.0]);
         end if;
         return Finish (S, True, Plain_Err, P.Value,
                        [1 => 1.0 / D, 2 => -Ops.Sinh (H) / D,
                         others => 0.0]);
      end;
   end Hyperbolic_From_Mean;

   function Parabolic_Mean_From_True
     (True_Anomaly : Measured; Corr : U.Correlation := U.Identity)
      return U.Propagated
   is
      S : U.Input_Set := Start (Corr);
   begin
      Add (S, "true_anomaly", True_Anomaly);
      S.Ranges (1) :=
        (Lo => -Pi, Hi => Pi, Has_Lo => True, Has_Hi => True);
      declare
         P : constant K.Result :=
           K.Parabolic_Mean_From_True (True_Anomaly.Value);
         T : constant Real := Ops.Tan (True_Anomaly.Value / 2.0);
         Q : constant Real := 1.0 + T * T;
      begin
         if not P.Ok then
            return Finish (S, False, P.Err, 0.0, [others => 0.0]);
         end if;
         return Finish (S, True, Plain_Err, P.Value,
                        [1 => Q * Q / 2.0, others => 0.0]);
      end;
   end Parabolic_Mean_From_True;

   function Flight_Path_Angle
     (E, Nu : Measured; Corr : U.Correlation := U.Identity)
      return U.Propagated
   is
      S : U.Input_Set := Start (Corr);
   begin
      Add (S, "e", E, Non_Neg);
      Add (S, "nu", Nu);
      declare
         P : constant Cl.Result := Cl.Flight_Path_Angle (E.Value, Nu.Value);
         Ec : constant Real := E.Value;
         Cn : constant Real := Ops.Cos (Nu.Value);
         D  : constant Real := 1.0 + 2.0 * Ec * Cn + Ec * Ec;
      begin
         if not P.Ok then
            return Finish (S, False, P.Err, 0.0, [others => 0.0]);
         end if;
         return Finish (S, True, Plain_Err, P.Value,
                        [1 => Ops.Sin (Nu.Value) / D,
                         2 => Ec * (Ec + Cn) / D, others => 0.0]);
      end;
   end Flight_Path_Angle;

   function Combined_Plane_Change
     (V1, V2, Angle : Measured; Corr : U.Correlation := U.Identity)
      return U.Propagated
   is
      S : U.Input_Set := Start (Corr);
   begin
      Add (S, "v1", V1, Non_Neg);
      Add (S, "v2", V2, Non_Neg);
      Add (S, "angle", Angle, Angle_P);
      declare
         P  : constant Man.Result :=
           Man.Combined_Plane_Change (V1.Value, V2.Value, Angle.Value);
         Cs : constant Real := Ops.Cos (Angle.Value);
         Dv : constant Real := (if P.Ok then P.Value else 0.0);
      begin
         if not P.Ok then
            return Finish (S, False, P.Err, 0.0, [others => 0.0]);
         end if;
         if Dv = 0.0 then
            return Finish (S, True, Plain_Err, Dv, [others => 0.0],
                           Pole => True);
         end if;
         return Finish
           (S, True, Plain_Err, Dv,
            [1 => (V1.Value - V2.Value * Cs) / Dv,
             2 => (V2.Value - V1.Value * Cs) / Dv,
             3 => V1.Value * V2.Value * Ops.Sin (Angle.Value) / Dv,
             others => 0.0]);
      end;
   end Combined_Plane_Change;

   function Departure_Delta_V
     (R, V_Inf, Mu : Measured; Corr : U.Correlation := U.Identity)
      return U.Propagated
   is
      S : U.Input_Set := Start (Corr);
   begin
      Add (S, "r", R, Non_Neg);
      Add (S, "v_inf", V_Inf, Non_Neg);
      Add (S, "mu", Mu, Non_Neg);
      declare
         P  : constant Man.Result :=
           Man.Departure_Delta_V (R.Value, V_Inf.Value, Mu.Value);
         Vc : constant Real := Ops.Sqrt (Mu.Value / R.Value);
         Sp : constant Real :=
           Ops.Sqrt (V_Inf.Value * V_Inf.Value + 2.0 * Mu.Value / R.Value);
      begin
         if not P.Ok then
            return Finish (S, False, P.Err, 0.0, [others => 0.0]);
         end if;
         return Finish
           (S, True, Plain_Err, P.Value,
            [1 => -Mu.Value / (R.Value * R.Value * Sp)
                  + Mu.Value / (2.0 * R.Value * R.Value * Vc),
             2 => V_Inf.Value / Sp,
             3 => 1.0 / (R.Value * Sp) - 1.0 / (2.0 * R.Value * Vc),
             others => 0.0]);
      end;
   end Departure_Delta_V;

   function Mean_Longitude_From_True
     (F, G, True_Longitude : Measured; Corr : U.Correlation := U.Identity)
      return U.Propagated
   is
      S : U.Input_Set := Start (Corr);
   begin
      Add (S, "f", F);
      Add (S, "g", G);
      Add (S, "true_longitude", True_Longitude);
      declare
         P  : constant Eq.Result :=
           Eq.Mean_Longitude_From_True
             (F.Value, G.Value, True_Longitude.Value);
         Ec : constant Real := Ops.Hypot (F.Value, G.Value);
         Gr : U.Gradient := [others => 0.0];
      begin
         if not P.Ok then
            return Finish (S, False, P.Err, 0.0, [others => 0.0]);
         end if;
         if Ec = 0.0 then
            --  Circular limit: ml = L - 2 (f sin L - g cos L) to first order.
            Gr := [1 => -2.0 * Ops.Sin (True_Longitude.Value),
                   2 => 2.0 * Ops.Cos (True_Longitude.Value),
                   3 => 1.0, others => 0.0];
         else
            declare
               Varpi : constant Real := Ops.Atan2 (G.Value, F.Value);
               Nu    : constant Real := True_Longitude.Value - Varpi;
               Cn    : constant Real := Ops.Cos (Nu);
               Eta2  : constant Real := (1.0 - Ec) * (1.0 + Ec);
               Dm_Nu : constant Real :=
                 Eta2 * Ops.Sqrt (Eta2) / ((1.0 + Ec * Cn) ** 2);
               --  Eccentric anomaly from the true anomaly.
               Ea    : constant Real :=
                 2.0 * Ops.Atan (Ops.Sqrt ((1.0 - Ec) / (1.0 + Ec))
                                 * Ops.Tan (Nu / 2.0));
               Dm_E  : constant Real :=
                 -Ops.Sin (Ea)
                 * (2.0 - Ec * Ops.Cos (Ea) - Ec * Ec) / Eta2;
               Df_E  : constant Real := F.Value / Ec;
               Dg_E  : constant Real := G.Value / Ec;
               Df_V  : constant Real := -G.Value / (Ec * Ec);
               Dg_V  : constant Real := F.Value / (Ec * Ec);
            begin
               Gr := [1 => Dm_E * Df_E + (1.0 - Dm_Nu) * Df_V,
                      2 => Dm_E * Dg_E + (1.0 - Dm_Nu) * Dg_V,
                      3 => Dm_Nu, others => 0.0];
            end;
         end if;
         return Finish (S, True, Plain_Err, P.Value, Gr);
      end;
   end Mean_Longitude_From_True;

   function Eccentric_Longitude_From_Mean
     (F, G, Mean_Longitude : Measured; Corr : U.Correlation := U.Identity)
      return U.Propagated
   is
      S : U.Input_Set := Start (Corr);
   begin
      Add (S, "f", F);
      Add (S, "g", G);
      Add (S, "mean_longitude", Mean_Longitude);
      declare
         P  : constant Eq.Result :=
           Eq.Eccentric_Longitude_From_Mean
             (F.Value, G.Value, Mean_Longitude.Value);
         Fl : constant Real := (if P.Ok then P.Value else 0.0);
         D  : constant Real :=
           1.0 - G.Value * Ops.Sin (Fl) - F.Value * Ops.Cos (Fl);
      begin
         if not P.Ok then
            return Finish (S, False, P.Err, 0.0, [others => 0.0]);
         end if;
         return Finish (S, True, Plain_Err, P.Value,
                        [1 => Ops.Sin (Fl) / D, 2 => -Ops.Cos (Fl) / D,
                         3 => 1.0 / D, others => 0.0]);
      end;
   end Eccentric_Longitude_From_Mean;

   --  Gradients of the three J2 rates (inputs a, e, i, mu, j2, r_eq).
   type Rate_Gradients is record
      Raan, Argp, Mean : U.Gradient := [others => 0.0];
   end record;

   function Rate_Grads (A, E, I, Mu, J2v, R_Eq : Real) return Rate_Gradients is
      N    : constant Real := Ops.Sqrt (Mu / A) / A;
      Eta2 : constant Real := (1.0 - E) * (1.0 + E);
      Eta  : constant Real := Ops.Sqrt (Eta2);
      Q    : constant Real := R_Eq / (A * Eta2);
      Kj   : constant Real := 1.5 * N * Q * Q;
      Kk   : constant Real := Kj * J2v;
      Cs   : constant Real := Ops.Cos (I);
      Sn   : constant Real := Ops.Sin (I);
      C2   : constant Real := Cs * Cs;
      --  dK / d (a, e, mu, j2, r_eq)
      Dk   : constant U.Gradient :=
        [1 => -3.5 * Kk / A, 2 => Kk * 4.0 * E / Eta2,
         3 => 0.0, 4 => Kk / (2.0 * Mu), 5 => Kj,
         6 => 2.0 * Kk / R_Eq, others => 0.0];
      Dn   : constant U.Gradient :=
        [1 => -1.5 * N / A, 4 => N / (2.0 * Mu), others => 0.0];
      R    : Rate_Gradients;
   begin
      for X in 1 .. 6 loop
         R.Raan (X) := -Cs * Dk (X);
         R.Argp (X) := (5.0 * C2 - 1.0) / 2.0 * Dk (X);
         R.Mean (X) := Dn (X) + Eta * (3.0 * C2 - 1.0) / 2.0 * Dk (X);
      end loop;
      R.Raan (3) := Kk * Sn;
      R.Argp (3) := -5.0 * Kk * Cs * Sn;
      R.Mean (3) := -3.0 * Kk * Eta * Cs * Sn;
      R.Mean (2) :=
        R.Mean (2) + Kk * (3.0 * C2 - 1.0) / 2.0 * (-E / Eta);
      return R;
   end Rate_Grads;

   procedure Add_J2_Inputs
     (S : in out U.Input_Set; A, E, I, Mu, J2, R_Eq : Measured) is
   begin
      Add (S, "a", A, Non_Neg);
      Add (S, "e", E, Unit_E);
      Add (S, "i", I, Angle_P);
      Add (S, "mu", Mu, Non_Neg);
      Add (S, "j2", J2);
      Add (S, "r_eq", R_Eq, Non_Neg);
   end Add_J2_Inputs;

   function Nodal_Period
     (A, E, I, Mu, J2, R_Eq : Measured;
      Corr : U.Correlation := U.Identity) return U.Propagated
   is
      S : U.Input_Set := Start (Corr);
   begin
      Add_J2_Inputs (S, A, E, I, Mu, J2, R_Eq);
      declare
         P : constant J.Result :=
           J.Nodal_Period
             (A.Value, E.Value, I.Value, Mu.Value, J2.Value, R_Eq.Value);
         Gr : U.Gradient := [others => 0.0];
      begin
         if not P.Ok then
            return Finish (S, False, P.Err, 0.0, [others => 0.0]);
         end if;
         declare
            Rg   : constant Rate_Gradients := Rate_Grads
              (A.Value, E.Value, I.Value, Mu.Value, J2.Value, R_Eq.Value);
            Rate : constant Real := 2.0 * Pi / P.Value;
         begin
            for X in 1 .. 6 loop
               Gr (X) := -P.Value / Rate * (Rg.Mean (X) + Rg.Argp (X));
            end loop;
         end;
         return Finish (S, True, Plain_Err, P.Value, Gr);
      end;
   end Nodal_Period;

   function Apsidal_Period
     (A, E, I, Mu, J2, R_Eq : Measured;
      Corr : U.Correlation := U.Identity) return U.Propagated
   is
      S : U.Input_Set := Start (Corr);
   begin
      Add_J2_Inputs (S, A, E, I, Mu, J2, R_Eq);
      declare
         P : constant J.Result :=
           J.Apsidal_Period
             (A.Value, E.Value, I.Value, Mu.Value, J2.Value, R_Eq.Value);
         Gr : U.Gradient := [others => 0.0];
      begin
         if not P.Ok then
            return Finish (S, False, P.Err, 0.0, [others => 0.0]);
         end if;
         declare
            Rg   : constant Rate_Gradients := Rate_Grads
              (A.Value, E.Value, I.Value, Mu.Value, J2.Value, R_Eq.Value);
            Rate : constant Real := 2.0 * Pi / P.Value;
            Sgn  : constant Real :=
              Ops.Copysign
                (1.0, (5.0 * Ops.Cos (I.Value) ** 2 - 1.0) * J2.Value);
         begin
            for X in 1 .. 6 loop
               Gr (X) := -P.Value * Sgn / Rate * Rg.Argp (X);
            end loop;
         end;
         return Finish (S, True, Plain_Err, P.Value, Gr);
      end;
   end Apsidal_Period;

   function Hohmann
     (R1, R2, Mu : Measured; Corr : U.Correlation := U.Identity)
      return Hohmann_Propagated
   is
      S : U.Input_Set := Start (Corr);
   begin
      Add (S, "r1", R1, Non_Neg);
      Add (S, "r2", R2, Non_Neg);
      Add (S, "mu", Mu, Non_Neg);
      declare
         P  : constant Man.Hohmann_Result :=
           Man.Hohmann (R1.Value, R2.Value, Mu.Value);
         X1 : constant Real := R1.Value;
         X2 : constant Real := R2.Value;
         Mv : constant Real := Mu.Value;
         Sm : constant Real := X1 + X2;
         D  : constant Real := (X2 - X1) / Sm;
         Q  : constant Real := Ops.Sqrt (2.0 * X2 / Sm);
         Pp : constant Real := Ops.Sqrt (2.0 * X1 / Sm);
         W  : constant Real := Ops.Sqrt (Mv / X1);
         Uu : constant Real := Ops.Sqrt (Mv / X2);
         Dd1 : constant Real := -2.0 * X2 / (Sm * Sm);
         Dd2 : constant Real := 2.0 * X1 / (Sm * Sm);
         Dq1 : constant Real := -X2 / (Q * Sm * Sm);
         Dq2 : constant Real := X1 / (Q * Sm * Sm);
         Dp1 : constant Real := X2 / (Pp * Sm * Sm);
         Dp2 : constant Real := -X1 / (Pp * Sm * Sm);
      begin
         if not P.Ok then
            return (Ok => False, Err => P.Err);
         end if;
         declare
            T renames P.Transfer;
            G1 : constant U.Gradient :=
              [1 => W * (Dd1 / (Q + 1.0) - D * Dq1 / ((Q + 1.0) ** 2))
                    - D / (Q + 1.0) * W / (2.0 * X1),
               2 => W * (Dd2 / (Q + 1.0) - D * Dq2 / ((Q + 1.0) ** 2)),
               3 => T.Dv1 / (2.0 * Mv), others => 0.0];
            G2 : constant U.Gradient :=
              [1 => Uu * (Dd1 / (1.0 + Pp) - D * Dp1 / ((1.0 + Pp) ** 2)),
               2 => Uu * (Dd2 / (1.0 + Pp) - D * Dp2 / ((1.0 + Pp) ** 2))
                    - D / (1.0 + Pp) * Uu / (2.0 * X2),
               3 => T.Dv2 / (2.0 * Mv), others => 0.0];
            G3 : constant U.Gradient :=
              [1 => 1.5 * T.Tof / Sm, 2 => 1.5 * T.Tof / Sm,
               3 => -T.Tof / (2.0 * Mv), others => 0.0];
         begin
            return (Ok => True,
                    Dv1 => Finish (S, True, Plain_Err, T.Dv1, G1),
                    Dv2 => Finish (S, True, Plain_Err, T.Dv2, G2),
                    Tof => Finish (S, True, Plain_Err, T.Tof, G3));
         end;
      end;
   end Hohmann;

   function J2_Rates
     (A, E, I, Mu, J2, R_Eq : Measured;
      Corr : U.Correlation := U.Identity) return J2_Rates_Propagated
   is
      S : U.Input_Set := Start (Corr);
   begin
      Add_J2_Inputs (S, A, E, I, Mu, J2, R_Eq);
      declare
         P : constant J.Rates_Result :=
           J.J2_Rates
             (A.Value, E.Value, I.Value, Mu.Value, J2.Value, R_Eq.Value);
      begin
         if not P.Ok then
            return (Ok => False, Err => P.Err);
         end if;
         declare
            Rg : constant Rate_Gradients := Rate_Grads
              (A.Value, E.Value, I.Value, Mu.Value, J2.Value, R_Eq.Value);
         begin
            return (Ok => True,
                    Raan_Dot =>
                      Finish (S, True, Plain_Err, P.Rates.Raan_Dot, Rg.Raan),
                    Argp_Dot =>
                      Finish (S, True, Plain_Err, P.Rates.Argp_Dot, Rg.Argp),
                    Mean_Anomaly_Dot =>
                      Finish (S, True, Plain_Err, P.Rates.Mean_Anomaly_Dot,
                              Rg.Mean));
         end;
      end;
   end J2_Rates;

   function Radius_At_True
     (P, E, Nu : Measured; Corr : U.Correlation := U.Identity)
      return U.Propagated
   is
      S : U.Input_Set := Start (Corr);
   begin
      Add (S, "p", P, Non_Neg);
      Add (S, "e", E, Non_Neg);
      Add (S, "nu", Nu);
      declare
         R  : constant Cl.Result :=
           Cl.Radius_At_True (P.Value, E.Value, Nu.Value);
         Cn : constant Real := Ops.Cos (Nu.Value);
         D  : constant Real := 1.0 + E.Value * Cn;
      begin
         if not R.Ok then
            return Finish (S, False, R.Err, 0.0, [others => 0.0]);
         end if;
         return Finish
           (S, True, Plain_Err, R.Value,
            [1 => 1.0 / D, 2 => -P.Value * Cn / (D * D),
             3 => P.Value * E.Value * Ops.Sin (Nu.Value) / (D * D),
             others => 0.0]);
      end;
   end Radius_At_True;

   function Speed_At_True
     (P, E, Nu, Mu : Measured; Corr : U.Correlation := U.Identity)
      return U.Propagated
   is
      S : U.Input_Set := Start (Corr);
   begin
      Add (S, "p", P, Non_Neg);
      Add (S, "e", E, Non_Neg);
      Add (S, "nu", Nu);
      Add (S, "mu", Mu, Non_Neg);
      declare
         R  : constant Cl.Result :=
           Cl.Speed_At_True (P.Value, E.Value, Nu.Value, Mu.Value);
         Cn : constant Real := Ops.Cos (Nu.Value);
         Sn : constant Real := Ops.Sin (Nu.Value);
         Ev : constant Real := E.Value;
         H  : constant Real := Ops.Hypot (1.0 + Ev * Cn, Ev * Sn);
         Kk : constant Real := Ops.Sqrt (Mu.Value / P.Value);
      begin
         if not R.Ok then
            return Finish (S, False, R.Err, 0.0, [others => 0.0]);
         end if;
         return Finish
           (S, True, Plain_Err, R.Value,
            [1 => -R.Value / (2.0 * P.Value),
             2 => Kk * (Cn + Ev) / H,
             3 => -Kk * Ev * Sn / H,
             4 => R.Value / (2.0 * Mu.Value), others => 0.0]);
      end;
   end Speed_At_True;

   function True_At_Radius
     (P, E, R : Measured; Corr : U.Correlation := U.Identity)
      return U.Propagated
   is
      S : U.Input_Set := Start (Corr);
   begin
      Add (S, "p", P, Non_Neg);
      Add (S, "e", E, Non_Neg);
      Add (S, "r", R, Non_Neg);
      declare
         T : constant Cl.Result :=
           Cl.True_At_Radius (P.Value, E.Value, R.Value);
      begin
         if not T.Ok then
            return Finish (S, False, T.Err, 0.0, [others => 0.0]);
         end if;
         declare
            X  : constant Real := (P.Value / R.Value - 1.0) / E.Value;
            Sq : constant Real := Ops.Sqrt ((1.0 - X) * (1.0 + X));
         begin
            if Sq = 0.0 then
               return Finish (S, True, Plain_Err, T.Value, [others => 0.0],
                              Pole => True);
            end if;
            return Finish
              (S, True, Plain_Err, T.Value,
               [1 => -1.0 / (R.Value * E.Value * Sq),
                2 => X / (E.Value * Sq),
                3 => P.Value / (R.Value * R.Value * E.Value * Sq),
                others => 0.0]);
         end;
      end;
   end True_At_Radius;

   function Plane_Change
     (V, Angle : Measured; Corr : U.Correlation := U.Identity)
      return U.Propagated
   is
      S : U.Input_Set := Start (Corr);
   begin
      Add (S, "v", V, Non_Neg);
      Add (S, "angle", Angle, Angle_P);
      declare
         R : constant Man.Result := Man.Plane_Change (V.Value, Angle.Value);
      begin
         if not R.Ok then
            return Finish (S, False, R.Err, 0.0, [others => 0.0]);
         end if;
         return Finish
           (S, True, Plain_Err, R.Value,
            [1 => 2.0 * Ops.Sin (Angle.Value / 2.0),
             2 => V.Value * Ops.Cos (Angle.Value / 2.0), others => 0.0]);
      end;
   end Plane_Change;

   function Rendezvous_Phase_Angle
     (R1, R2, Mu : Measured; Corr : U.Correlation := U.Identity)
      return U.Propagated
   is
      S : U.Input_Set := Start (Corr);
   begin
      Add (S, "r1", R1, Non_Neg);
      Add (S, "r2", R2, Non_Neg);
      Add (S, "mu", Mu, Non_Neg);
      declare
         R : constant Man.Result :=
           Man.Rendezvous_Phase_Angle (R1.Value, R2.Value, Mu.Value);
         Q : constant Real := (R1.Value + R2.Value) / (2.0 * R2.Value);
         C : constant Real := -1.5 * Pi * Ops.Sqrt (Q);
      begin
         if not R.Ok then
            return Finish (S, False, R.Err, 0.0, [others => 0.0]);
         end if;
         --  phi = pi (1 - q^(3/2)), q = (r1 + r2) / (2 r2); mu drops out.
         return Finish
           (S, True, Plain_Err, R.Value,
            [1 => C / (2.0 * R2.Value),
             2 => -C * R1.Value / (2.0 * R2.Value * R2.Value),
             others => 0.0]);
      end;
   end Rendezvous_Phase_Angle;

   function True_From_Parabolic_Mean
     (Mean_Anomaly : Measured; Corr : U.Correlation := U.Identity)
      return U.Propagated
   is
      S : U.Input_Set := Start (Corr);
   begin
      Add (S, "mean_anomaly", Mean_Anomaly);
      declare
         R  : constant K.Result :=
           K.True_From_Parabolic_Mean (Mean_Anomaly.Value);
         M  : constant Real := Mean_Anomaly.Value;
         A3 : constant Real := Ops.Asinh (1.5 * M) / 3.0;
         D  : constant Real := 2.0 * Ops.Sinh (A3);
         Dd : constant Real :=
           Ops.Cosh (A3) / Ops.Sqrt (1.0 + 2.25 * M * M);
      begin
         if not R.Ok then
            return Finish (S, False, R.Err, 0.0, [others => 0.0]);
         end if;
         return Finish (S, True, Plain_Err, R.Value,
                        [1 => 2.0 * Dd / (1.0 + D * D), others => 0.0]);
      end;
   end True_From_Parabolic_Mean;

   function Sun_Synchronous_Inclination
     (A, E, Raan_Dot, Mu, J2, R_Eq : Measured;
      Corr : U.Correlation := U.Identity) return U.Propagated
   is
      S : U.Input_Set := Start (Corr);
   begin
      Add (S, "a", A, Non_Neg);
      Add (S, "e", E, Unit_E);
      Add (S, "raan_dot", Raan_Dot);
      Add (S, "mu", Mu, Non_Neg);
      Add (S, "j2", J2);
      Add (S, "r_eq", R_Eq, Non_Neg);
      declare
         R  : constant J.Result :=
           J.Sun_Synchronous_Inclination
             (A.Value, E.Value, Raan_Dot.Value, Mu.Value, J2.Value,
              R_Eq.Value);
         Ev : constant Real := E.Value;
         Eta2 : constant Real := (1.0 - Ev) * (1.0 + Ev);
         Kk : constant Real :=
           1.5 * (Ops.Sqrt (Mu.Value / A.Value) / A.Value) * J2.Value
           * (R_Eq.Value / (A.Value * Eta2)) ** 2;
         C  : constant Real := -Raan_Dot.Value / Kk;
         Sq : constant Real := Ops.Sqrt ((1.0 - C) * (1.0 + C));
      begin
         if not R.Ok then
            return Finish (S, False, R.Err, 0.0, [others => 0.0]);
         end if;
         if Sq = 0.0 then
            return Finish (S, True, Plain_Err, R.Value, [others => 0.0],
                           Pole => True);
         end if;
         --  i = acos (c), c = -raan_dot / K: di/dx = c (d ln K / dx) / sin i.
         declare
            F : constant Real := C / Sq;
         begin
            return Finish
              (S, True, Plain_Err, R.Value,
               [1 => -3.5 * F / A.Value,
                2 => 4.0 * Ev / Eta2 * F,
                3 => 1.0 / (Kk * Sq),
                4 => 0.5 * F / Mu.Value,
                5 => F / J2.Value,
                6 => 2.0 * F / R_Eq.Value, others => 0.0]);
         end;
      end;
   end Sun_Synchronous_Inclination;

   function Sun_Synchronous_Semi_Major_Axis
     (E, I, Raan_Dot, Mu, J2, R_Eq : Measured;
      Corr : U.Correlation := U.Identity) return U.Propagated
   is
      S : U.Input_Set := Start (Corr);
   begin
      Add (S, "e", E, Unit_E);
      Add (S, "i", I, Angle_P);
      Add (S, "raan_dot", Raan_Dot);
      Add (S, "mu", Mu, Non_Neg);
      Add (S, "j2", J2);
      Add (S, "r_eq", R_Eq, Non_Neg);
      declare
         R  : constant J.Result :=
           J.Sun_Synchronous_Semi_Major_Axis
             (E.Value, I.Value, Raan_Dot.Value, Mu.Value, J2.Value,
              R_Eq.Value);
         Eta2 : constant Real := (1.0 - E.Value) * (1.0 + E.Value);
         --  a = B^(2/7); d a / d x = a (2/7) d ln B / d x.
         F : constant Real := (if R.Ok then 2.0 * R.Value / 7.0 else 0.0);
      begin
         if not R.Ok then
            return Finish (S, False, R.Err, 0.0, [others => 0.0]);
         end if;
         return Finish
           (S, True, Plain_Err, R.Value,
            [1 => F * 4.0 * E.Value / Eta2,
             2 => -F * Ops.Tan (I.Value),
             3 => -F / Raan_Dot.Value,
             4 => F * 0.5 / Mu.Value,
             5 => F / J2.Value,
             6 => F * 2.0 / R_Eq.Value, others => 0.0]);
      end;
   end Sun_Synchronous_Semi_Major_Axis;

   function True_Longitude_From_Mean
     (F, G, Mean_Longitude : Measured; Corr : U.Correlation := U.Identity)
      return U.Propagated
   is
      S : U.Input_Set := Start (Corr);
   begin
      Add (S, "f", F);
      Add (S, "g", G);
      Add (S, "mean_longitude", Mean_Longitude);
      declare
         P  : constant Eq.Result :=
           Eq.True_Longitude_From_Mean
             (F.Value, G.Value, Mean_Longitude.Value);
         Ec : constant Real := Ops.Hypot (F.Value, G.Value);
         Gr : U.Gradient := [others => 0.0];
      begin
         if not P.Ok then
            return Finish (S, False, P.Err, 0.0, [others => 0.0]);
         end if;
         if Ec = 0.0 then
            --  Circular limit: l = ml + 2 (f sin ml - g cos ml), first order.
            Gr := [1 => 2.0 * Ops.Sin (Mean_Longitude.Value),
                   2 => -2.0 * Ops.Cos (Mean_Longitude.Value),
                   3 => 1.0, others => 0.0];
         else
            declare
               Varpi : constant Real := Ops.Atan2 (G.Value, F.Value);
               Nu    : constant Real := P.Value - Varpi;
               Eta   : constant Real := Ops.Sqrt ((1.0 - Ec) * (1.0 + Ec));
               Ea    : constant Real :=
                 2.0 * Ops.Atan (Ops.Sqrt ((1.0 - Ec) / (1.0 + Ec))
                                 * Ops.Tan (Nu / 2.0));
               W     : constant Real := 1.0 - Ec * Ops.Cos (Ea);
               --  nu (M, e): d nu / d M, d nu / d e at constant M.
               Nm    : constant Real := Eta / (W * W);
               Ne    : constant Real :=
                 Ops.Sin (Ea) / W * (Eta / W + 1.0 / Eta);
            begin
               Gr := [1 => Ne * F.Value / Ec + (1.0 - Nm) * (-G.Value)
                           / (Ec * Ec),
                      2 => Ne * G.Value / Ec + (1.0 - Nm) * F.Value
                           / (Ec * Ec),
                      3 => Nm, others => 0.0];
            end;
         end if;
         return Finish (S, True, Plain_Err, P.Value, Gr);
      end;
   end True_Longitude_From_Mean;

   --  Series sum (-psi)^k / (2k + first)!, k = 0 .. 20, for abs psi <= 1.
   function Ser (Psi : Real; First : Positive) return Real is
      Term : Real := 1.0;
      Sum  : Real;
   begin
      for N in 1 .. First loop
         Term := Term / Real (N);
      end loop;
      Sum := Term;
      for Kk in 1 .. 20 loop
         Term := -Term * Psi
           / (Real (2 * Kk + First - 1) * Real (2 * Kk + First));
         Sum := Sum + Term;
      end loop;
      return Sum;
   end Ser;

   function Stumpff_C2
     (Psi : Measured; Corr : U.Correlation := U.Identity)
      return U.Propagated
   is
      S : U.Input_Set := Start (Corr);
   begin
      Add (S, "psi", Psi);
      declare
         P : constant St.Result := St.Stumpff_C2 (Psi.Value);
         X : constant Real := Psi.Value;
         D : Real;
      begin
         if not P.Ok then
            return Finish (S, False, P.Err, 0.0, [others => 0.0]);
         end if;
         if abs X <= 1.0 then
            D := -(Ser (X, 3) - 2.0 * Ser (X, 4)) / 2.0;
         else
            declare
               C3 : constant St.Result := St.Stumpff_C3 (X);
            begin
               D := (1.0 - X * C3.Value - 2.0 * P.Value) / (2.0 * X);
            end;
         end if;
         return Finish (S, True, Plain_Err, P.Value, [1 => D, others => 0.0]);
      end;
   end Stumpff_C2;

   function Stumpff_C3
     (Psi : Measured; Corr : U.Correlation := U.Identity)
      return U.Propagated
   is
      S : U.Input_Set := Start (Corr);
   begin
      Add (S, "psi", Psi);
      declare
         P : constant St.Result := St.Stumpff_C3 (Psi.Value);
         X : constant Real := Psi.Value;
         D : Real;
      begin
         if not P.Ok then
            return Finish (S, False, P.Err, 0.0, [others => 0.0]);
         end if;
         if abs X <= 1.0 then
            D := -(Ser (X, 4) - 3.0 * Ser (X, 5)) / 2.0;
         else
            declare
               C2 : constant St.Result := St.Stumpff_C2 (X);
            begin
               D := (C2.Value - 3.0 * P.Value) / (2.0 * X);
            end;
         end if;
         return Finish (S, True, Plain_Err, P.Value, [1 => D, others => 0.0]);
      end;
   end Stumpff_C3;

   function Phasing
     (R, Phase : Measured; Revs : Interfaces.Unsigned_32; Mu : Measured;
      Corr : U.Correlation := U.Identity) return Hohmann_Propagated
   is
      S : U.Input_Set := Start (Corr);
      Tau : constant Real := 2.0 * Pi;
   begin
      Add (S, "r", R, Non_Neg);
      Add (S, "phase", Phase);
      S.Ranges (2) := (Lo => -Tau, Hi => Tau, Has_Lo => True, Has_Hi => True);
      Add (S, "mu", Mu, Non_Neg);
      declare
         P : constant Man.Hohmann_Result :=
           Man.Phasing (R.Value, Phase.Value, Revs, Mu.Value);
      begin
         if not P.Ok then
            return (Ok => False, Err => P.Err);
         end if;
         declare
            N   : constant Real := Real (Revs);
            Q   : constant Real := 1.0 - Phase.Value / (Tau * N);
            Gap : constant Real := Ops.Exp (-2.0 / 3.0 * Ops.Ln (Q)) - 1.0;
            W   : constant Real := Ops.Sqrt (1.0 - Gap);
            Sg  : constant Real := (if Gap < 0.0 then -1.0 else 1.0);
            C   : constant Real := Ops.Sqrt (Mu.Value / R.Value);
            Dg  : constant Real :=
              Ops.Exp (-5.0 / 3.0 * Ops.Ln (Q)) / (3.0 * Pi * N);
            Dd  : constant Real :=
              Sg * C * ((W + 1.0) + Gap / (2.0 * W)) / ((W + 1.0) ** 2);
            Dv  : constant Real := P.Transfer.Dv1;
            Tof : constant Real := P.Transfer.Tof;
            G1  : constant U.Gradient :=
              [1 => -Dv / (2.0 * R.Value), 2 => Dd * Dg,
               3 => Dv / (2.0 * Mu.Value), others => 0.0];
            G3  : constant U.Gradient :=
              [1 => 1.5 * Tof / R.Value, 2 => -R.Value / C,
               3 => -Tof / (2.0 * Mu.Value), others => 0.0];
            Zero : constant Boolean := Gap = 0.0;
         begin
            return (Ok => True,
                    Dv1 => Finish (S, True, Plain_Err, Dv, G1, Pole => Zero),
                    Dv2 => Finish (S, True, Plain_Err, Dv, G1, Pole => Zero),
                    Tof => Finish (S, True, Plain_Err, Tof, G3));
         end;
      end;
   end Phasing;

end Ricemath_Orbit.Measured_Orbit;