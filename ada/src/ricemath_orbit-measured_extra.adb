with Ada.Numerics;
with Ricemath_Orbit.Float_Ops;

package body Ricemath_Orbit.Measured_Extra with SPARK_Mode => Off is

   package Ops is new Ricemath_Orbit.Float_Ops (Real);

   Pi : constant Real := Real (Ada.Numerics.Pi);

   --  Forward-mode dual number: a value and its gradient over the inputs.
   type Dual is record
      V : Real := 0.0;
      G : U.Gradient := [others => 0.0];
   end record;

   function Var (X : Real; N : Positive) return Dual is
     (V => X,
      G => [for I in U.Gradient'Range => (if I = N then 1.0 else 0.0)]);

   function Cst (X : Real) return Dual is (V => X, G => [others => 0.0]);

   function "+" (A, B : Dual) return Dual is
     (V => A.V + B.V,
      G => [for I in U.Gradient'Range => A.G (I) + B.G (I)]);

   function "-" (A, B : Dual) return Dual is
     (V => A.V - B.V,
      G => [for I in U.Gradient'Range => A.G (I) - B.G (I)]);

   function "-" (A : Dual) return Dual is
     (V => -A.V, G => [for I in U.Gradient'Range => -A.G (I)]);

   function "*" (A, B : Dual) return Dual is
     (V => A.V * B.V,
      G => [for I in U.Gradient'Range => A.G (I) * B.V + A.V * B.G (I)]);

   function "/" (A, B : Dual) return Dual is
     (V => A.V / B.V,
      G => [for I in U.Gradient'Range =>
              (A.G (I) * B.V - A.V * B.G (I)) / (B.V * B.V)]);

   function Sqrt (A : Dual) return Dual is
      R : constant Real := Ops.Sqrt (A.V);
   begin
      return (V => R, G => [for I in U.Gradient'Range =>
                              A.G (I) / (2.0 * R)]);
   end Sqrt;

   function Sin (A : Dual) return Dual is
      C : constant Real := Ops.Cos (A.V);
   begin
      return (V => Ops.Sin (A.V),
              G => [for I in U.Gradient'Range => C * A.G (I)]);
   end Sin;

   function Cos (A : Dual) return Dual is
      S : constant Real := -Ops.Sin (A.V);
   begin
      return (V => Ops.Cos (A.V),
              G => [for I in U.Gradient'Range => S * A.G (I)]);
   end Cos;

   function Atan2 (Y, X : Dual) return Dual is
      Q : constant Real := X.V * X.V + Y.V * Y.V;
   begin
      return (V => Ops.Atan2 (Y.V, X.V),
              G => [for I in U.Gradient'Range =>
                      (X.V * Y.G (I) - Y.V * X.G (I)) / Q]);
   end Atan2;

   function Abs_D (A : Dual) return Dual is (if A.V < 0.0 then -A else A);

   --  Mean anomaly of a true anomaly on an ellipse.
   function Mean_Of_True (Nu, E : Dual) return Dual is
      Q  : constant Dual := Sqrt ((Cst (1.0) - E) * (Cst (1.0) + E));
      Ea : constant Dual := Atan2 (Q * Sin (Nu), E + Cos (Nu));
   begin
      return Ea - E * Sin (Ea);
   end Mean_Of_True;

   --  True anomaly of a mean anomaly on an ellipse: the eccentric anomaly
   --  is the plain root, its slopes come from the implicit derivative.
   function True_Of_Mean (M, E : Dual; Ea : Real) return Dual is
      D  : constant Real := 1.0 - E.V * Ops.Cos (Ea);
      Sn : constant Real := Ops.Sin (Ea);
      Ed : constant Dual :=
        (V => Ea,
         G => [for I in U.Gradient'Range => (M.G (I) + Sn * E.G (I)) / D]);
      Q  : constant Dual := Sqrt ((Cst (1.0) - E) * (Cst (1.0) + E));
   begin
      return Atan2 (Q * Sin (Ed), Cos (Ed) - E);
   end True_Of_Mean;

   function Start (Corr : U.Correlation) return U.Input_Set is
     (Count => 0, Names => [others => <>], Values => [others => 0.0],
      Std_Dev => [others => 0.0], Ranges => [others => <>], Corr => Corr);

   procedure Add
     (S : in out U.Input_Set; Name : String; M : Measured;
      Non_Neg : Boolean := False)
   is
      N : constant Positive := S.Count + 1;
   begin
      S.Count := N;
      S.Names (N) := To_Text (Name);
      S.Values (N) := M.Value;
      S.Std_Dev (N) := M.Std_Dev;
      if Non_Neg then
         S.Ranges (N) :=
           (Lo => 0.0, Hi => 0.0, Has_Lo => True, Has_Hi => False);
      end if;
   end Add;

   function Out_Of
     (S : U.Input_Set; Plain : Real; D : Dual) return U.Propagated
   is
      C : constant U.Propagated := U.Check (S);
   begin
      if not C.Ok then
         return C;
      end if;
      return U.Make (Plain, D.G, S, U.Note_Of (C.Item));
   end Out_Of;

   function Bielliptic
     (R1, Rb, R2, Mu : Measured; Corr : U.Correlation := U.Identity)
      return Bielliptic_Propagated
   is
      S : U.Input_Set := Start (Corr);
   begin
      Add (S, "r1", R1, True);
      Add (S, "rb", Rb);
      Add (S, "r2", R2, True);
      Add (S, "mu", Mu, True);
      S.Ranges (2) :=
        (Lo => Ops.F_Max (R1.Value, R2.Value), Hi => 0.0, Has_Lo => True,
         Has_Hi => False);
      declare
         C : constant U.Propagated := U.Check (S);
         P : constant Man.Bi_Elliptic_Result :=
           Man.Bielliptic (R1.Value, Rb.Value, R2.Value, Mu.Value);
      begin
         if not C.Ok then
            return (Ok => False, Err => C.Err);
         end if;
         if not P.Ok then
            return (Ok => False, Err => P.Err);
         end if;
         declare
            A1 : constant Dual := Var (R1.Value, 1);
            B  : constant Dual := Var (Rb.Value, 2);
            A2 : constant Dual := Var (R2.Value, 3);
            M  : constant Dual := Var (Mu.Value, 4);
            One : constant Dual := Cst (1.0);
            Two : constant Dual := Cst (2.0);
            Sm : constant Dual := A1 + B;
            D  : constant Dual := (B - A1) / Sm;
            Q  : constant Dual := Sqrt (Two * B / Sm);
            Dv1 : constant Dual := Sqrt (M / A1) * D / (Q + One);
            X  : constant Dual := A2 / (A2 + B);
            Y  : constant Dual := A1 / (A1 + B);
            Gap : constant Dual := B * (A2 - A1) / ((A2 + B) * (A1 + B));
            Dv2 : constant Dual :=
              Sqrt (Two * M / B) * Gap / (Sqrt (X) + Sqrt (Y));
            Qb : constant Dual := Sqrt (Two * B / (A2 + B));
            Dv3 : constant Dual :=
              -(Sqrt (M / A2) * (B - A2) / (A2 + B) / (One + Qb));
            H1 : constant Dual := (A1 + B) * Cst (0.5);
            H2 : constant Dual := (A2 + B) * Cst (0.5);
            Tof : constant Dual :=
              Cst (Pi) * (H1 * Sqrt (H1 / M) + H2 * Sqrt (H2 / M));
            T renames P.Transfer;
         begin
            return (Ok => True,
                    Dv1 => Out_Of (S, T.Dv1, Dv1),
                    Dv2 => Out_Of (S, T.Dv2, Dv2),
                    Dv3 => Out_Of (S, T.Dv3, Dv3),
                    Tof => Out_Of (S, T.Tof, Tof));
         end;
      end;
   end Bielliptic;

   function Ellipse_Only return Ricemath_Orbit.Error is
     (Invalid_Input_Error ("e", "the gradient is written for e < 1"));

   function Mean_Motion (P, E, Mu : Dual) return Dual is
      Q : constant Dual := (Cst (1.0) - E) * (Cst (1.0) + E);
   begin
      return Sqrt (Mu * Q * Q * Q / (P * P * P));
   end Mean_Motion;

   function True_From_Mean
     (Mean_Anomaly, E : Measured; Corr : U.Correlation := U.Identity)
      return U.Propagated
   is
      S : U.Input_Set := Start (Corr);
   begin
      Add (S, "mean_anomaly", Mean_Anomaly);
      Add (S, "e", E);
      S.Ranges (2) :=
        (Lo => 0.0, Hi => 1.0, Has_Lo => True, Has_Hi => True);
      declare
         C  : constant U.Propagated := U.Check (S);
         P  : constant K.Result :=
           K.True_From_Mean (Mean_Anomaly.Value, E.Value);
         Ea : constant K.Result :=
           K.Eccentric_From_Mean (Mean_Anomaly.Value, E.Value);
      begin
         if not C.Ok then
            return C;
         elsif not P.Ok then
            return (Ok => False, Err => P.Err);
         elsif E.Value >= 1.0 or else not Ea.Ok then
            return (Ok => False, Err => Ellipse_Only);
         end if;
         return Out_Of
           (S, P.Value,
            True_Of_Mean (Var (Mean_Anomaly.Value, 1), Var (E.Value, 2),
                          Ea.Value));
      end;
   end True_From_Mean;

   function Time_Of_Flight
     (P, E, Nu1, Nu2, Mu : Measured; Corr : U.Correlation := U.Identity)
      return U.Propagated
   is
      S : U.Input_Set := Start (Corr);
   begin
      Add (S, "p", P, True);
      Add (S, "e", E);
      Add (S, "nu1", Nu1);
      Add (S, "nu2", Nu2);
      Add (S, "mu", Mu, True);
      S.Ranges (2) :=
        (Lo => 0.0, Hi => 1.0, Has_Lo => True, Has_Hi => True);
      declare
         C : constant U.Propagated := U.Check (S);
         R : constant K.Result :=
           K.Time_Of_Flight (P.Value, E.Value, Nu1.Value, Nu2.Value, Mu.Value);
      begin
         if not C.Ok then
            return C;
         elsif not R.Ok then
            return (Ok => False, Err => R.Err);
         elsif E.Value >= 1.0 then
            return (Ok => False, Err => Ellipse_Only);
         end if;
         declare
            Dp : constant Dual := Var (P.Value, 1);
            De : constant Dual := Var (E.Value, 2);
            Dm : constant Dual := Var (Mu.Value, 5);
            M1 : constant Dual := Mean_Of_True (Var (Nu1.Value, 3), De);
            M2 : constant Dual := Mean_Of_True (Var (Nu2.Value, 4), De);
            N  : constant Dual := Mean_Motion (Dp, De, Dm);
            --  The whole-period count k of the plain call is a constant:
            --  t = (m2 - m1) / n + k 2 pi / n with k = round (...).
            Raw : constant Dual := (M2 - M1) / N;
            Per : constant Real := 2.0 * Pi / N.V;
            K_N : constant Real := Ops.Round ((R.Value - Raw.V) / Per);
            T   : constant Dual :=
              Raw + Cst (K_N * 2.0 * Pi) / N;
            O   : constant U.Propagated := Out_Of (S, R.Value, T);
         begin
            if O.Ok and then U.Is_Available (O.Item)
              and then (R.Value - 2.0 * U.Std_Dev (O.Item) < 0.0
                        or else R.Value + 2.0 * U.Std_Dev (O.Item) >= Per)
            then
               return (Ok => True,
                       Item => U.Unavailable_Output ("jump"),
                       Grad => [others => 0.0], Count => S.Count);
            end if;
            return O;
         end;
      end;
   end Time_Of_Flight;

   function True_At_Time
     (P, E, Nu0, Dt, Mu : Measured; Corr : U.Correlation := U.Identity)
      return U.Propagated
   is
      S : U.Input_Set := Start (Corr);
   begin
      Add (S, "p", P, True);
      Add (S, "e", E);
      Add (S, "nu0", Nu0);
      Add (S, "dt", Dt);
      Add (S, "mu", Mu, True);
      S.Ranges (2) :=
        (Lo => 0.0, Hi => 1.0, Has_Lo => True, Has_Hi => True);
      declare
         C : constant U.Propagated := U.Check (S);
         R : constant K.Result :=
           K.True_At_Time (P.Value, E.Value, Nu0.Value, Dt.Value, Mu.Value);
      begin
         if not C.Ok then
            return C;
         elsif not R.Ok then
            return (Ok => False, Err => R.Err);
         elsif E.Value >= 1.0 then
            return (Ok => False, Err => Ellipse_Only);
         end if;
         declare
            Dp : constant Dual := Var (P.Value, 1);
            De : constant Dual := Var (E.Value, 2);
            Dm : constant Dual := Var (Mu.Value, 5);
            M0 : constant Dual := Mean_Of_True (Var (Nu0.Value, 3), De);
            N  : constant Dual := Mean_Motion (Dp, De, Dm);
            Mt : constant Dual := M0 + N * Var (Dt.Value, 4);
            --  The plain call wraps the mean anomaly to (-pi, pi]; the
            --  wrap is a constant shift, so the slopes are unchanged.
            Mw : constant Real :=
              Mt.V - 2.0 * Pi * Ops.Round (Mt.V / (2.0 * Pi));
            Ea : constant K.Result := K.Eccentric_From_Mean (Mw, E.Value);
         begin
            if not Ea.Ok then
               return (Ok => False, Err => Ea.Err);
            end if;
            declare
               Mm : constant Dual := (V => Mw, G => Mt.G);
               T  : constant Dual := True_Of_Mean (Mm, De, Ea.Value);
               O  : constant U.Propagated := Out_Of (S, R.Value, T);
            begin
               if O.Ok and then U.Is_Available (O.Item)
                 and then Ops.Abs_Of (R.Value) + 2.0 * U.Std_Dev (O.Item) >= Pi
               then
                  return (Ok => True,
                          Item => U.Unavailable_Output ("jump"),
                          Grad => [others => 0.0], Count => S.Count);
               end if;
               return O;
            end;
         end;
      end;
   end True_At_Time;

   function Classical_To_Delaunay
     (P, E, I, Raan, Argp, Nu, Mu : Measured;
      Corr : U.Correlation := U.Identity) return Delaunay_Propagated
   is
      S : U.Input_Set := Start (Corr);
   begin
      Add (S, "p", P);
      Add (S, "e", E);
      Add (S, "i", I);
      Add (S, "raan", Raan);
      Add (S, "argp", Argp);
      Add (S, "nu", Nu);
      Add (S, "mu", Mu);
      S.Ranges (2) :=
        (Lo => 0.0, Hi => 1.0, Has_Lo => True, Has_Hi => True);
      S.Ranges (3) :=
        (Lo => 0.0, Hi => Pi, Has_Lo => True, Has_Hi => True);
      declare
         C : constant U.Propagated := U.Check (S);
         R : constant Cl.Delaunay_Result :=
           Cl.Classical_To_Delaunay
             ((P => P.Value, E => E.Value, I => I.Value, Raan => Raan.Value,
               Argp => Argp.Value, Nu => Nu.Value), Mu.Value);
      begin
         if not C.Ok then
            return (Ok => False, Err => C.Err);
         elsif not R.Ok then
            return (Ok => False, Err => R.Err);
         end if;
         declare
            Dp : constant Dual := Var (P.Value, 1);
            De : constant Dual := Var (E.Value, 2);
            Di : constant Dual := Var (I.Value, 3);
            Dm : constant Dual := Var (Mu.Value, 7);
            One : constant Dual := Cst (1.0);
            Gg : constant Dual := Sqrt (Dm) * Sqrt (Dp);
            Ll : constant Dual := Gg / Sqrt ((One - De) * (One + De));
            Hh : constant Dual := Gg * Cos (Di);
            Ml : constant Dual := Mean_Of_True (Var (Nu.Value, 6), De);
            V  : Cl.Delaunay renames R.Value;
         begin
            return (Ok => True,
                    Big_L => Out_Of (S, V.Big_L, Ll),
                    Big_G => Out_Of (S, V.Big_G, Gg),
                    Big_H => Out_Of (S, V.Big_H, Hh),
                    L => Out_Of (S, V.L, Ml),
                    G => Out_Of (S, V.G, Var (Argp.Value, 5)),
                    H => Out_Of (S, V.H, Var (Raan.Value, 4)));
         end;
      end;
   end Classical_To_Delaunay;

   function Delaunay_To_Classical
     (Big_L, Big_G, Big_H, L, G, H, Mu : Measured;
      Corr : U.Correlation := U.Identity) return Classical_Propagated
   is
      S : U.Input_Set := Start (Corr);
   begin
      Add (S, "big_l", Big_L, True);
      Add (S, "big_g", Big_G, True);
      Add (S, "big_h", Big_H);
      Add (S, "l", L);
      Add (S, "g", G);
      Add (S, "h", H);
      Add (S, "mu", Mu);
      declare
         C : constant U.Propagated := U.Check (S);
         R : constant Cl.Classical_Result :=
           Cl.Delaunay_To_Classical
             ((Big_L => Big_L.Value, Big_G => Big_G.Value,
               Big_H => Big_H.Value, L => L.Value, G => G.Value,
               H => H.Value), Mu.Value);
      begin
         if not C.Ok then
            return (Ok => False, Err => C.Err);
         elsif not R.Ok then
            return (Ok => False, Err => R.Err);
         end if;
         declare
            One : constant Dual := Cst (1.0);
            Dl  : constant Dual := Var (Big_L.Value, 1);
            Dg  : constant Dual := Var (Big_G.Value, 2);
            Dh  : constant Dual := Var (Big_H.Value, 3);
            Dm  : constant Dual := Var (Mu.Value, 7);
            Ratio : constant Dual := Dg / Dl;
            Ecc : constant Dual := Sqrt ((Dl - Dg) / Dl) * Sqrt (One + Ratio);
            Rp  : constant Dual := Dg / Sqrt (Dm);
            Cosine : constant Dual := Dh / Dg;
            Sine : constant Dual :=
              Sqrt ((Dg - Abs_D (Dh)) / Dg) * Sqrt (One + Abs_D (Cosine));
            Ea : constant K.Result :=
              K.Eccentric_From_Mean (L.Value, R.Value.E);
         begin
            if not Ea.Ok then
               return (Ok => False, Err => Ea.Err);
            end if;
            declare
               Nu : constant Dual :=
                 True_Of_Mean (Var (L.Value, 4), Ecc, Ea.Value);
               V  : Ty.Classical renames R.Value;
            begin
               return (Ok => True,
                       P => Out_Of (S, V.P, Rp * Rp),
                       E => Out_Of (S, V.E, Ecc),
                       I => Out_Of (S, V.I, Atan2 (Sine, Cosine)),
                       Raan => Out_Of (S, V.Raan, Var (H.Value, 6)),
                       Argp => Out_Of (S, V.Argp, Var (G.Value, 5)),
                       Nu => Out_Of (S, V.Nu, Nu));
            end;
         end;
      end;
   end Delaunay_To_Classical;

   function Classical_To_State
     (P, E, I, Raan, Argp, Nu, Mu : Measured;
      Corr : U.Correlation := U.Identity) return State_Propagated
   is
      S : U.Input_Set := Start (Corr);
   begin
      Add (S, "p", P);
      Add (S, "e", E);
      Add (S, "i", I);
      Add (S, "raan", Raan);
      Add (S, "argp", Argp);
      Add (S, "nu", Nu);
      Add (S, "mu", Mu);
      S.Ranges (2) :=
        (Lo => 0.0, Hi => 0.0, Has_Lo => True, Has_Hi => False);
      S.Ranges (3) :=
        (Lo => 0.0, Hi => Pi, Has_Lo => True, Has_Hi => True);
      declare
         C : constant U.Propagated := U.Check (S);
         R : constant Cl.State_Result :=
           Cl.Classical_To_State
             ((P => P.Value, E => E.Value, I => I.Value, Raan => Raan.Value,
               Argp => Argp.Value, Nu => Nu.Value), Mu.Value);
      begin
         if not C.Ok then
            return (Ok => False, Err => C.Err);
         elsif not R.Ok then
            return (Ok => False, Err => R.Err);
         end if;
         declare
            One : constant Dual := Cst (1.0);
            Dp : constant Dual := Var (P.Value, 1);
            De : constant Dual := Var (E.Value, 2);
            Di : constant Dual := Var (I.Value, 3);
            Dr : constant Dual := Var (Raan.Value, 4);
            Da : constant Dual := Var (Argp.Value, 5);
            Dn : constant Dual := Var (Nu.Value, 6);
            Dm : constant Dual := Var (Mu.Value, 7);
            D  : constant Dual := One + De * Cos (Dn);
            Uu : constant Dual := Da + Dn;
            Co : constant Dual := Cos (Dr);
            So : constant Dual := Sin (Dr);
            Cu : constant Dual := Cos (Uu);
            Su : constant Dual := Sin (Uu);
            Ci : constant Dual := Cos (Di);
            Si : constant Dual := Sin (Di);
            Rad : constant array (1 .. 3) of Dual :=
              [Co * Cu - So * Su * Ci, So * Cu + Co * Su * Ci, Su * Si];
            Tra : constant array (1 .. 3) of Dual :=
              [-(Co * Su) - So * Cu * Ci, -(So * Su) + Co * Cu * Ci,
               Cu * Si];
            Kk : constant Dual := Sqrt (Dm / Dp);
            A  : constant Dual := Dp / D;
            B  : constant Dual := Kk * De * Sin (Dn);
            W  : constant Dual := Kk * D;
            Res : State_Propagated;
         begin
            Res := (Ok => True, R => <>, V => <>);
            for J in 1 .. 3 loop
               Res.R (J) := Out_Of (S, R.Value.R (J), A * Rad (J));
               Res.V (J) :=
                 Out_Of (S, R.Value.V (J), B * Rad (J) + W * Tra (J));
            end loop;
            return Res;
         end;
      end;
   end Classical_To_State;

   function Classical_To_Equinoctial
     (P, E, I, Raan, Argp, Nu : Measured; Corr : U.Correlation := U.Identity)
      return Equinoctial_Propagated
   is
      S : U.Input_Set := Start (Corr);
   begin
      Add (S, "p", P, True);
      Add (S, "e", E, True);
      Add (S, "i", I);
      Add (S, "raan", Raan);
      Add (S, "argp", Argp);
      Add (S, "nu", Nu);
      declare
         C : constant U.Propagated := U.Check (S);
         R : constant Eq.Equinoctial_Result :=
           Eq.Classical_To_Equinoctial
             ((P => P.Value, E => E.Value, I => I.Value, Raan => Raan.Value,
               Argp => Argp.Value, Nu => Nu.Value));
      begin
         if not C.Ok then
            return (Ok => False, Err => C.Err);
         elsif not R.Ok then
            return (Ok => False, Err => R.Err);
         end if;
         declare
            Half : constant Dual := Var (I.Value, 3) * Cst (0.5);
            De   : constant Dual := Var (E.Value, 2);
            Dr   : constant Dual := Var (Raan.Value, 4);
            Lp   : constant Dual := Var (Argp.Value, 5) + Dr;
            T    : constant Dual := Sin (Half) / Cos (Half);
            V    : Ty.Equinoctial renames R.Value;
         begin
            return (Ok => True,
                    P => Out_Of (S, V.P, Var (P.Value, 1)),
                    F => Out_Of (S, V.F, De * Cos (Lp)),
                    G => Out_Of (S, V.G, De * Sin (Lp)),
                    H => Out_Of (S, V.H, T * Cos (Dr)),
                    K => Out_Of (S, V.K, T * Sin (Dr)),
                    L => Out_Of (S, V.L, Lp + Var (Nu.Value, 6)));
         end;
      end;
   end Classical_To_Equinoctial;

   function Equinoctial_To_Classical
     (P, F, G, H, K, L : Measured; Corr : U.Correlation := U.Identity)
      return Classical_Propagated
   is
      S : U.Input_Set := Start (Corr);
   begin
      Add (S, "p", P, True);
      Add (S, "f", F);
      Add (S, "g", G);
      Add (S, "h", H);
      Add (S, "k", K);
      Add (S, "l", L);
      declare
         C : constant U.Propagated := U.Check (S);
         R : constant Eq.Classical_Result :=
           Eq.Equinoctial_To_Classical
             ((P => P.Value, F => F.Value, G => G.Value, H => H.Value,
               K => K.Value, L => L.Value));
      begin
         if not C.Ok then
            return (Ok => False, Err => C.Err);
         elsif not R.Ok then
            return (Ok => False, Err => R.Err);
         end if;
         declare
            Df   : constant Dual := Var (F.Value, 2);
            Dg   : constant Dual := Var (G.Value, 3);
            Dh   : constant Dual := Var (H.Value, 4);
            Dk   : constant Dual := Var (K.Value, 5);
            Raan : constant Dual := Atan2 (Dk, Dh);
            Lp   : constant Dual := Atan2 (Dg, Df);
            V    : Ty.Classical renames R.Value;
         begin
            return (Ok => True,
                    P => Out_Of (S, V.P, Var (P.Value, 1)),
                    E => Out_Of (S, V.E, Sqrt (Df * Df + Dg * Dg)),
                    I => Out_Of
                      (S, V.I,
                       Cst (2.0)
                       * Atan2 (Sqrt (Dh * Dh + Dk * Dk), Cst (1.0))),
                    Raan => Out_Of (S, V.Raan, Raan),
                    Argp => Out_Of (S, V.Argp, Lp - Raan),
                    Nu => Out_Of (S, V.Nu, Var (L.Value, 6) - Lp));
         end;
      end;
   end Equinoctial_To_Classical;

   function Equinoctial_To_State
     (P, F, G, H, K, L, Mu : Measured; Corr : U.Correlation := U.Identity)
      return State_Propagated
   is
      S : U.Input_Set := Start (Corr);
   begin
      Add (S, "p", P, True);
      Add (S, "f", F);
      Add (S, "g", G);
      Add (S, "h", H);
      Add (S, "k", K);
      Add (S, "l", L);
      Add (S, "mu", Mu, True);
      declare
         C : constant U.Propagated := U.Check (S);
         R : constant Eq.State_Result :=
           Eq.Equinoctial_To_State
             ((P => P.Value, F => F.Value, G => G.Value, H => H.Value,
               K => K.Value, L => L.Value), Mu.Value);
      begin
         if not C.Ok then
            return (Ok => False, Err => C.Err);
         elsif not R.Ok then
            return (Ok => False, Err => R.Err);
         end if;
         declare
            One : constant Dual := Cst (1.0);
            Two : constant Dual := Cst (2.0);
            Dp : constant Dual := Var (P.Value, 1);
            Df : constant Dual := Var (F.Value, 2);
            Dg : constant Dual := Var (G.Value, 3);
            Dh : constant Dual := Var (H.Value, 4);
            Dk : constant Dual := Var (K.Value, 5);
            Dl : constant Dual := Var (L.Value, 6);
            Dm : constant Dual := Var (Mu.Value, 7);
            Cl_D : constant Dual := Cos (Dl);
            Sl_D : constant Dual := Sin (Dl);
            W   : constant Dual := One + Df * Cl_D + Dg * Sl_D;
            Inv : constant Dual := One / (One + Dh * Dh + Dk * Dk);
            Fh  : constant array (1 .. 3) of Dual :=
              [Inv * (One - Dk * Dk + Dh * Dh), Inv * (Two * Dh * Dk),
               Inv * (-(Two * Dk))];
            Gh  : constant array (1 .. 3) of Dual :=
              [Inv * (Two * Dh * Dk), Inv * (One + Dk * Dk - Dh * Dh),
               Inv * (Two * Dh)];
            Rs  : constant Dual := Dp / W;
            Vs  : constant Dual := Sqrt (Dm / Dp);
            Res : State_Propagated;
         begin
            Res := (Ok => True, R => <>, V => <>);
            for J in 1 .. 3 loop
               Res.R (J) :=
                 Out_Of (S, R.Value.R (J),
                         Rs * (Cl_D * Fh (J) + Sl_D * Gh (J)));
               Res.V (J) :=
                 Out_Of (S, R.Value.V (J),
                         Vs * (-(Dg + Sl_D) * Fh (J) + (Df + Cl_D) * Gh (J)));
            end loop;
            return Res;
         end;
      end;
   end Equinoctial_To_State;

   --  Slopes of the Stumpff functions at psi (series near zero).
   function C2_Slope (Psi, C2, C3 : Real) return Real is
     (if Ops.Abs_Of (Psi) < 1.0e-2
      then -1.0 / 24.0 + Psi * (1.0 / 360.0 + Psi * (-1.0 / 13440.0
           + Psi * (1.0 / 907200.0)))
      else (1.0 - Psi * C3 - 2.0 * C2) / (2.0 * Psi));

   function C3_Slope (Psi, C2, C3 : Real) return Real is
     (if Ops.Abs_Of (Psi) < 1.0e-2
      then -1.0 / 120.0 + Psi * (1.0 / 2520.0 + Psi * (-1.0 / 120960.0
           + Psi * (1.0 / 9979200.0)))
      else (C2 - 3.0 * C3) / (2.0 * Psi));

   function Universal_Anomaly
     (R0, Rv0, Alpha, Dt, Mu : Measured; Corr : U.Correlation := U.Identity)
      return U.Propagated
   is
      S : U.Input_Set := Start (Corr);
   begin
      Add (S, "r0", R0, True);
      Add (S, "rv0", Rv0);
      Add (S, "alpha", Alpha);
      Add (S, "dt", Dt);
      Add (S, "mu", Mu, True);
      declare
         C : constant U.Propagated := U.Check (S);
         R : constant Pr.Result :=
           Pr.Universal_Anomaly
             (R0.Value, Rv0.Value, Alpha.Value, Dt.Value, Mu.Value);
      begin
         if not C.Ok then
            return C;
         elsif not R.Ok then
            return (Ok => False, Err => R.Err);
         end if;
         declare
            Chi : constant Real := R.Value;
            Psi : constant Real := Alpha.Value * Chi * Chi;
            C2r : constant St.Result := St.Stumpff_C2 (Psi);
            C3r : constant St.Result := St.Stumpff_C3 (Psi);
         begin
            if not C2r.Ok then
               return (Ok => False, Err => C2r.Err);
            elsif not C3r.Ok then
               return (Ok => False, Err => C3r.Err);
            end if;
            declare
               C2 : constant Real := C2r.Value;
               C3 : constant Real := C3r.Value;
               Dr : constant Dual := Var (R0.Value, 1);
               Dv : constant Dual := Var (Rv0.Value, 2);
               Da : constant Dual := Var (Alpha.Value, 3);
               Dd : constant Dual := Var (Dt.Value, 4);
               Dm : constant Dual := Var (Mu.Value, 5);
               Dpsi : constant Dual := Da * Cst (Chi * Chi);
               S2 : constant Real := C2_Slope (Psi, C2, C3);
               S3 : constant Real := C3_Slope (Psi, C2, C3);
               Dc2 : constant Dual :=
                 (V => C2, G => [for I in U.Gradient'Range =>
                                   S2 * Dpsi.G (I)]);
               Dc3 : constant Dual :=
                 (V => C3, G => [for I in U.Gradient'Range =>
                                   S3 * Dpsi.G (I)]);
               Sm : constant Dual := Sqrt (Dm);
               F  : constant Dual :=
                 (Dv / Sm) * Cst (Chi * Chi) * Dc2
                 + (Cst (1.0) - Da * Dr) * Cst (Chi * Chi * Chi) * Dc3
                 + Dr * Cst (Chi) - Sm * Dd;
               Fp : constant Real :=
                 Chi * Chi * C2
                 + (Rv0.Value / Ops.Sqrt (Mu.Value)) * Chi * (1.0 - Psi * C3)
                 + R0.Value * (1.0 - Psi * C2);
            begin
               return Out_Of
                 (S, Chi,
                  (V => Chi,
                   G => [for I in U.Gradient'Range => -F.G (I) / Fp]));
            end;
         end;
      end;
   end Universal_Anomaly;

   function Propagate_J2_Secular
     (P, E, I, Raan, Argp, Nu, Dt, Mu, J2, R_Eq : Measured;
      Corr : U.Correlation := U.Identity) return Classical_Propagated
   is
      S : U.Input_Set := Start (Corr);
   begin
      Add (S, "p", P, True);
      Add (S, "e", E);
      Add (S, "i", I);
      Add (S, "raan", Raan);
      Add (S, "argp", Argp);
      Add (S, "nu", Nu);
      Add (S, "dt", Dt);
      Add (S, "mu", Mu, True);
      Add (S, "j2", J2);
      Add (S, "r_eq", R_Eq, True);
      S.Ranges (2) :=
        (Lo => 0.0, Hi => 1.0, Has_Lo => True, Has_Hi => True);
      S.Ranges (3) :=
        (Lo => 0.0, Hi => Pi, Has_Lo => True, Has_Hi => True);
      declare
         C : constant U.Propagated := U.Check (S);
         R : constant Pr.Classical_Result :=
           Pr.Propagate_J2_Secular
             ((P => P.Value, E => E.Value, I => I.Value, Raan => Raan.Value,
               Argp => Argp.Value, Nu => Nu.Value),
              Dt.Value, Mu.Value, J2.Value, R_Eq.Value);
      begin
         if not C.Ok then
            return (Ok => False, Err => C.Err);
         elsif not R.Ok then
            return (Ok => False, Err => R.Err);
         end if;
         declare
            One : constant Dual := Cst (1.0);
            Dp : constant Dual := Var (P.Value, 1);
            De : constant Dual := Var (E.Value, 2);
            Di : constant Dual := Var (I.Value, 3);
            Dt_D : constant Dual := Var (Dt.Value, 7);
            Dm : constant Dual := Var (Mu.Value, 8);
            Dj : constant Dual := Var (J2.Value, 9);
            Dq : constant Dual := Var (R_Eq.Value, 10);
            Gap : constant Dual := One - De;
            Sum : constant Dual := One + De;
            A   : constant Dual := Dp / (Gap * Sum);
            N   : constant Dual := Sqrt (Dm / A) / A;
            Pa  : constant Dual := A * Gap * Sum;
            Q   : constant Dual := Dq / Pa;
            Kk  : constant Dual := Cst (1.5) * N * Dj * Q * Q;
            Eta : constant Dual := Sqrt (Gap * Sum);
            Cs  : constant Dual := Cos (Di);
            C2  : constant Dual := Cs * Cs;
            Raan_Rate : constant Dual := -(Kk * Cs);
            Argp_Rate : constant Dual :=
              Kk * (Cst (5.0) * C2 - One) / Cst (2.0);
            Mean_Rate : constant Dual :=
              N + Kk * Eta * (Cst (3.0) * C2 - One) / Cst (2.0);
            Raan1 : constant Dual := Var (Raan.Value, 4) + Raan_Rate * Dt_D;
            Argp1 : constant Dual := Var (Argp.Value, 5) + Argp_Rate * Dt_D;
            Mean0 : constant Dual :=
              Mean_Of_True (Var (Nu.Value, 6), De);
            Mean1 : constant Dual := Mean0 + Mean_Rate * Dt_D;
            Pl : Ty.Classical renames R.Value;
            --  Wrapped mean anomaly after the step, from the plain result.
            M1 : constant Dual :=
              (V => Mean_Of_True (Cst (Pl.Nu), Cst (E.Value)).V,
               G => Mean1.G);
            Ea : constant K.Result := K.Eccentric_From_Mean (M1.V, E.Value);
            Res : Classical_Propagated;

            function Wrapped
              (Plain : Real; D : Dual; Dist : Real) return U.Propagated
            is
               O : constant U.Propagated := Out_Of (S, Plain, D);
            begin
               if O.Ok and then U.Is_Available (O.Item)
                 and then U.Std_Dev (O.Item) > 0.0
                 and then Dist <= 2.0 * U.Std_Dev (O.Item)
               then
                  return (Ok => True,
                          Item => U.Unavailable_Output ("jump"),
                          Grad => [others => 0.0], Count => S.Count);
               end if;
               return O;
            end Wrapped;
         begin
            if E.Value >= 1.0 or else not Ea.Ok then
               return (Ok => False, Err => Ellipse_Only);
            end if;
            Res := (Ok => True, others => <>);
            Res.P := Out_Of (S, Pl.P, Dp);
            Res.E := Out_Of (S, Pl.E, De);
            Res.I := Out_Of (S, Pl.I, Di);
            Res.Raan := Wrapped
              (Pl.Raan, Raan1, Ops.F_Min (Pl.Raan, 2.0 * Pi - Pl.Raan));
            Res.Argp := Wrapped
              (Pl.Argp, Argp1, Ops.F_Min (Pl.Argp, 2.0 * Pi - Pl.Argp));
            Res.Nu := Wrapped
              (Pl.Nu, True_Of_Mean (M1, De, Ea.Value),
               Pi - Ops.Abs_Of (Pl.Nu));
            return Res;
         end;
      end;
   end Propagate_J2_Secular;

end Ricemath_Orbit.Measured_Extra;
