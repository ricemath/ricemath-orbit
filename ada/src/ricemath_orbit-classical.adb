with Ada.Numerics;
with Ricemath_Orbit.Float_Ops;
with Ricemath_Orbit.Vector;

package body Ricemath_Orbit.Classical with SPARK_Mode => Off is

   package Ops is new Ricemath_Orbit.Float_Ops (Real);
   package V is new Ricemath_Orbit.Vector (Real, Ty);

   --  Largest Real not above the real pi (Real'Pred steps down).
   function Clamp_Inclination (I : Real) return Real is
      X : Real := I;
   begin
      while Ops.Is_Finite (X)
        and then Long_Float (X) > Long_Float (Ada.Numerics.Pi)
      loop
         X := Real'Pred (X);
      end loop;
      return X;
   end Clamp_Inclination;

   type Reals is array (Positive range <>) of Real;

   Pi  : constant Real := Real (Ada.Numerics.Pi);
   Tau : constant Real := Real (2.0 * Ada.Numerics.Pi);

   type Check (Ok : Boolean := True) is record
      case Ok is
         when True  => null;
         when False => Err : Ricemath_Orbit.Error;
      end case;
   end record;

   Passed : constant Check := (Ok => True);

   function Check_Finite (Name : String; X : Real) return Check is
     (if Ops.Is_Finite (X) then Passed
      else (Ok => False,
            Err => Invalid_Input_Error (Name, "must be finite")));

   function Check_Positive (Name : String; X : Real) return Check is
     (if Ops.Is_Finite (X) and then X > 0.0 then Passed
      else (Ok => False,
            Err => Invalid_Input_Error
                     (Name, "must be finite and greater than 0")));

   function Check_Conic_E (E : Real) return Check is
     (if Ops.Is_Finite (E) and then E >= 0.0 then Passed
      else (Ok => False,
            Err => Invalid_Input_Error
                     ("e", "must be finite and at least 0")));

   function Check_Elliptic_E (E : Real) return Check is
     (if Ops.Is_Finite (E) and then E >= 0.0 and then E < 1.0 then Passed
      else (Ok => False,
            Err => Invalid_Input_Error
                     ("e", "must be finite, at least 0 and less than 1")));

   function Check_Inclination (I : Real) return Check is
     --  The represented input is compared with pi before pi is rounded.
     (if Ops.Is_Finite (I) and then I >= 0.0
        and then Long_Float (I) <= Long_Float (Ada.Numerics.Pi)
      then Passed
      else (Ok => False,
            Err => Invalid_Input_Error
                     ("i", "must be finite and in [0, pi]")));

   function Check_Value (X : Real) return Check is
     (if Ops.Is_Finite (X) then Passed
      else (Ok => False,
            Err => No_Value_Error
                     ("the result is not a finite value of the type")));

   function Check_Elements
     (E : Ty.Classical; Mu : Real; Elliptic : Boolean) return Check
   is
      C : Check := Check_Positive ("p", E.P);
   begin
      if C.Ok then
         C := (if Elliptic then Check_Elliptic_E (E.E)
               else Check_Conic_E (E.E));
      end if;
      if C.Ok then
         C := Check_Inclination (E.I);
      end if;
      if C.Ok then
         C := Check_Finite ("raan", E.Raan);
      end if;
      if C.Ok then
         C := Check_Finite ("argp", E.Argp);
      end if;
      if C.Ok then
         C := Check_Finite ("nu", E.Nu);
      end if;
      if C.Ok then
         C := Check_Positive ("mu", Mu);
      end if;
      return C;
   end Check_Elements;

   function All_Finite (A : Ty.Vector) return Boolean is
     (Ops.Is_Finite (A (1)) and then Ops.Is_Finite (A (2))
      and then Ops.Is_Finite (A (3)));

   function Divide (A : Ty.Vector; D : Real) return Ty.Vector is
     ([A (1) / D, A (2) / D, A (3) / D]);

   function Positive_Angle (Angle : Real) return Real is
      Wrapped : Real;
   begin
      if Angle < 0.0 then
         Wrapped := Angle + Tau;
         return (if Wrapped >= Tau then 0.0 else Wrapped);
      end if;
      return Angle;
   end Positive_Angle;

   function Classical_To_State
     (Elements : Ty.Classical; Mu : Real) return State_Result
   is
      C : constant Check := Check_Elements (Elements, Mu, False);
      D, U, Co, So, Cu, Su, Ci, Si, Kk : Real;
      Radial, Transverse, Pos, Vel : Ty.Vector;
   begin
      if not C.Ok then
         return (Ok => False, Err => C.Err);
      end if;
      D := 1.0 + Elements.E * Ops.Cos (Elements.Nu);
      if D <= 0.0
        or else (Elements.E >= 1.0 and then Ops.Abs_Of (Elements.Nu) >= Pi)
      then
         return (Ok => False,
                 Err => No_Value_Error
                          ("no point of the conic at this true anomaly"));
      end if;
      U := Elements.Argp + Elements.Nu;
      if not Ops.Is_Finite (U) then
         return (Ok => False, Err => Check_Value (U).Err);
      end if;
      Co := Ops.Cos (Elements.Raan);
      So := Ops.Sin (Elements.Raan);
      Cu := Ops.Cos (U);
      Su := Ops.Sin (U);
      Ci := Ops.Cos (Elements.I);
      Si := Ops.Sin (Elements.I);
      Radial := [Co * Cu - So * Su * Ci, So * Cu + Co * Su * Ci, Su * Si];
      Transverse :=
        [-Co * Su - So * Cu * Ci, -So * Su + Co * Cu * Ci, Cu * Si];
      Kk := Ops.Sqrt (Mu / Elements.P);
      Pos := V.Scale (Elements.P / D, Radial);
      Vel := V.Add (V.Scale (Kk * Elements.E * Ops.Sin (Elements.Nu), Radial),
                    V.Scale (Kk * D, Transverse));
      if not All_Finite (Pos) or else not All_Finite (Vel) then
         return (Ok => False,
                 Err => No_Value_Error
                          ("the result is not a finite value of the type"));
      end if;
      return (Ok => True, Value => (R => Pos, V => Vel));
   end Classical_To_State;

   function State_To_Classical
     (State : Ty.State; Mu : Real) return Classical_Result
   is
      R  : constant Ty.Vector := State.R;
      Vv : constant Ty.Vector := State.V;
      C  : Check;
      H, Xhat, Yhat, Ev : Ty.Vector;
      Hn, Rn, P, Hx, Hy, Hz, Nn, I, Raan, E, Argp, U, Nu : Real;
   begin
      if not All_Finite (R)
        or else (R (1) = 0.0 and then R (2) = 0.0 and then R (3) = 0.0)
      then
         return (Ok => False,
                 Err => Invalid_Input_Error
                          ("r", "must be finite and not the zero vector"));
      end if;
      if not All_Finite (Vv) then
         return (Ok => False,
                 Err => Invalid_Input_Error ("v", "must be finite"));
      end if;
      C := Check_Positive ("mu", Mu);
      if not C.Ok then
         return (Ok => False, Err => C.Err);
      end if;
      H := V.Cross (R, Vv);
      Hn := V.Norm (H);
      C := Check_Value (Hn);
      if not C.Ok then
         return (Ok => False, Err => C.Err);
      end if;
      if Hn = 0.0 then
         return (Ok => False,
                 Err => No_Value_Error
                          ("a straight-line orbit has no orbital plane"));
      end if;
      P := Hn * Hn / Mu;
      Hx := H (1);
      Hy := H (2);
      Hz := H (3);
      Nn := Ops.Hypot (Hx, Hy);
      I := Clamp_Inclination (Ops.Atan2 (Nn, Hz));
      if Nn > 0.0 then
         Raan := Positive_Angle (Ops.Atan2 (Hx, -Hy));
         Xhat := [-Hy / Nn, Hx / Nn, 0.0];
      else
         Raan := 0.0;
         Xhat := [1.0, 0.0, 0.0];
      end if;
      Yhat := V.Cross (Divide (H, Hn), Xhat);
      Rn := V.Norm (R);
      Ev := V.Sub (Divide (V.Cross (Vv, H), Mu), Divide (R, Rn));
      E := V.Norm (Ev);
      Argp := (if E = 0.0 then 0.0
               else Ops.Atan2 (V.Dot (Ev, Yhat), V.Dot (Ev, Xhat)));
      U := Ops.Atan2 (V.Dot (R, Yhat), V.Dot (R, Xhat));
      Nu := U - Argp;
      if Nu <= -Pi then
         Nu := Nu + Tau;
      elsif Nu > Pi then
         Nu := Nu - Tau;
      end if;
      Argp := Positive_Angle (Argp);
      for X of Reals'[P, Rn, E, I, Raan, Argp, Nu] loop
         if not Ops.Is_Finite (X) then
            return (Ok => False, Err => Check_Value (X).Err);
         end if;
      end loop;
      return (Ok => True,
              Value => (P => P, E => E, I => I, Raan => Raan,
                        Argp => Argp, Nu => Nu));
   end State_To_Classical;

   function Classical_To_Delaunay
     (Elements : Ty.Classical; Mu : Real) return Delaunay_Result
   is
      C : constant Check := Check_Elements (Elements, Mu, True);
      Big_G, Big_L : Real;
   begin
      if not C.Ok then
         return (Ok => False, Err => C.Err);
      end if;
      Big_G := Ops.Sqrt (Mu) * Ops.Sqrt (Elements.P);
      if not Ops.Is_Finite (Big_G) then
         return (Ok => False, Err => Check_Value (Big_G).Err);
      end if;
      Big_L := Big_G / Ops.Sqrt ((1.0 - Elements.E) * (1.0 + Elements.E));
      if not Ops.Is_Finite (Big_L) then
         return (Ok => False, Err => Check_Value (Big_L).Err);
      end if;
      declare
         Ecc : constant A.Result :=
           A.Eccentric_From_True (Elements.Nu, Elements.E);
      begin
         if not Ecc.Ok then
            return (Ok => False, Err => Ecc.Err);
         end if;
         declare
            Mean : constant A.Result :=
              A.Mean_From_Eccentric (Ecc.Value, Elements.E);
         begin
            if not Mean.Ok then
               return (Ok => False, Err => Mean.Err);
            end if;
            return (Ok => True,
                    Value => (Big_L => Big_L, Big_G => Big_G,
                              Big_H => Big_G * Ops.Cos (Elements.I),
                              L => Mean.Value, G => Elements.Argp,
                              H => Elements.Raan));
         end;
      end;
   end Classical_To_Delaunay;

   function Check_Delaunay (D : Delaunay; Mu : Real) return Check is
      C : Check := Check_Positive ("big_l", D.Big_L);
   begin
      if C.Ok and then not (Ops.Is_Finite (D.Big_G) and then D.Big_G > 0.0
                            and then D.Big_G <= D.Big_L)
      then
         C := (Ok => False,
               Err => Invalid_Input_Error
                        ("big_g", "must be finite and in (0, L]"));
      end if;
      if C.Ok and then not (Ops.Is_Finite (D.Big_H)
                            and then Ops.Abs_Of (D.Big_H) <= D.Big_G)
      then
         C := (Ok => False,
               Err => Invalid_Input_Error
                        ("big_h", "must be finite and in [-G, G]"));
      end if;
      if C.Ok then
         C := Check_Finite ("l", D.L);
      end if;
      if C.Ok then
         C := Check_Finite ("g", D.G);
      end if;
      if C.Ok then
         C := Check_Finite ("h", D.H);
      end if;
      return (if C.Ok then Check_Positive ("mu", Mu) else C);
   end Check_Delaunay;

   function Delaunay_To_Classical
     (D : Delaunay; Mu : Real) return Classical_Result
   is
      C : constant Check := Check_Delaunay (D, Mu);
      Ratio, E, Root_P, P, Cosine, Sine : Real;
   begin
      if not C.Ok then
         return (Ok => False, Err => C.Err);
      end if;
      Ratio := D.Big_G / D.Big_L;
      E := Ops.Sqrt ((D.Big_L - D.Big_G) / D.Big_L) * Ops.Sqrt (1.0 + Ratio);
      if E >= 1.0 then
         return (Ok => False,
                 Err => No_Value_Error
                          ("the eccentricity rounds outside the "
                           & "elliptic domain"));
      end if;
      Root_P := D.Big_G / Ops.Sqrt (Mu);
      P := Root_P * Root_P;
      if not Ops.Is_Finite (P) then
         return (Ok => False, Err => Check_Value (P).Err);
      end if;
      if P <= 0.0 then
         return (Ok => False,
                 Err => No_Value_Error ("the semi-latus rectum underflows"));
      end if;
      Cosine := D.Big_H / D.Big_G;
      Sine := Ops.Sqrt ((D.Big_G - Ops.Abs_Of (D.Big_H)) / D.Big_G)
              * Ops.Sqrt (1.0 + Ops.Abs_Of (Cosine));
      declare
         Nu : constant K.Result := K.True_From_Mean (D.L, E);
      begin
         if not Nu.Ok then
            return (Ok => False, Err => Nu.Err);
         end if;
         return (Ok => True,
                 Value => (P => P, E => E, I => Clamp_Inclination
                                  (Ops.Atan2 (Sine, Cosine)),
                           Raan => D.H, Argp => D.G, Nu => Nu.Value));
      end;
   end Delaunay_To_Classical;

   procedure Conic_Components
     (E, Nu : Real; D, Radial : out Real; C : out Check) is
   begin
      D := 1.0 + E * Ops.Cos (Nu);
      Radial := 0.0;
      C := Check_Value (D);
      if not C.Ok then
         return;
      end if;
      if D <= 0.0 then
         C := (Ok => False,
               Err => No_Value_Error
                        ("no point of the conic at this true anomaly"));
         return;
      end if;
      Radial := E * Ops.Sin (Nu);
      C := Check_Value (Radial);
   end Conic_Components;

   function Finite_Result (X : Real) return Result is
     (if Ops.Is_Finite (X) then (Ok => True, Value => X)
      else (Ok => False, Err => Check_Value (X).Err));

   function Flight_Path_Angle (E, Nu : Real) return Result is
      C : Check := Check_Conic_E (E);
      D, Radial : Real;
   begin
      if C.Ok then
         C := Check_Finite ("nu", Nu);
      end if;
      if C.Ok then
         Conic_Components (E, Nu, D, Radial, C);
      end if;
      if not C.Ok then
         return (Ok => False, Err => C.Err);
      end if;
      return Finite_Result (Ops.Atan2 (Radial, D));
   end Flight_Path_Angle;

   function Radius_At_True (P, E, Nu : Real) return Result is
      C : Check := Check_Positive ("p", P);
      D, Radial : Real;
   begin
      if C.Ok then
         C := Check_Conic_E (E);
      end if;
      if C.Ok then
         C := Check_Finite ("nu", Nu);
      end if;
      if C.Ok then
         Conic_Components (E, Nu, D, Radial, C);
      end if;
      if not C.Ok then
         return (Ok => False, Err => C.Err);
      end if;
      return Finite_Result (P / D);
   end Radius_At_True;

   function Speed_At_True (P, E, Nu, Mu : Real) return Result is
      C : Check := Check_Positive ("p", P);
      D, Radial : Real;
   begin
      if C.Ok then
         C := Check_Conic_E (E);
      end if;
      if C.Ok then
         C := Check_Finite ("nu", Nu);
      end if;
      if C.Ok then
         C := Check_Positive ("mu", Mu);
      end if;
      if C.Ok then
         Conic_Components (E, Nu, D, Radial, C);
      end if;
      if not C.Ok then
         return (Ok => False, Err => C.Err);
      end if;
      return Finite_Result (Ops.Sqrt (Mu / P) * Ops.Hypot (D, Radial));
   end Speed_At_True;

   function True_At_Radius (P, E, R : Real) return Result is
      C : Check := Check_Positive ("p", P);
      Cosine : Real;
   begin
      if C.Ok then
         C := Check_Conic_E (E);
      end if;
      if C.Ok then
         C := Check_Positive ("r", R);
      end if;
      if not C.Ok then
         return (Ok => False, Err => C.Err);
      end if;
      if E = 0.0 then
         return (Ok => False,
                 Err => No_Value_Error
                          ("a circle does not determine a true anomaly "
                           & "from radius"));
      end if;
      Cosine := (P / R - 1.0) / E;
      if not Ops.Is_Finite (Cosine) then
         return (Ok => False, Err => Check_Value (Cosine).Err);
      end if;
      if Ops.Abs_Of (Cosine) > 1.0 then
         return (Ok => False,
                 Err => No_Value_Error
                          ("the radius is not reachable on this conic"));
      end if;
      return Finite_Result (Ops.Acos (Cosine));
   end True_At_Radius;

end Ricemath_Orbit.Classical;
