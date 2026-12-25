with Ada.Numerics;
with Ricemath_Orbit.Float_Ops;

package body Ricemath_Orbit.Measured_Orbit with SPARK_Mode => Off is

   package Ops is new Ricemath_Orbit.Float_Ops (Real);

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
         6 => 2.0 * Kk / R_Eq];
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

end Ricemath_Orbit.Measured_Orbit;
