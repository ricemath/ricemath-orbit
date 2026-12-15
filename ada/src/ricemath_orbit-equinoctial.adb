with Ada.Numerics;
with Ricemath_Orbit.Float_Ops;
with Ricemath_Orbit.Vector;
package body Ricemath_Orbit.Equinoctial with SPARK_Mode => Off is
   package O is new Ricemath_Orbit.Float_Ops (Real);
   package V is new Ricemath_Orbit.Vector (Real, Ty);
   type Reals is array (Positive range <>) of Real;
   Pi_64 : constant Long_Float := Ada.Numerics.Pi;
   Tau_64 : constant Long_Float := 2.0 * Ada.Numerics.Pi;
   Pi : constant Real := Real (Pi_64);
   Tau : constant Real := Real (Tau_64);
   type Check (Ok : Boolean := True) is record
      case Ok is
         when True => null;
         when False => Err : Ricemath_Orbit.Error;
      end case;
   end record;
   function Finite (Name : String; X : Real) return Check is
     (if O.Is_Finite (X) then (Ok => True) else
        (Ok => False, Err => Invalid_Input_Error (Name, "must be finite")));
   function Positive (Name : String; X : Real) return Check is
     (if O.Is_Finite (X) and then X > 0.0 then (Ok => True) else
        (Ok => False, Err => Invalid_Input_Error
           (Name, "must be finite and greater than 0")));
   function Nonfinite return Error is
     (No_Value_Error ("the result is not a finite value of the type"));
   function Check_Elements (E : Ty.Equinoctial) return Check is
      C : Check := Positive ("p", E.P);
   begin
      if C.Ok then C := Finite ("f", E.F); end if;
      if C.Ok then C := Finite ("g", E.G); end if;
      if C.Ok then C := Finite ("h", E.H); end if;
      if C.Ok then C := Finite ("k", E.K); end if;
      if C.Ok then C := Finite ("l", E.L); end if;
      return C;
   end Check_Elements;
   function Checked (E : Ty.Equinoctial) return Equinoctial_Result is
   begin
      for X of Reals'[E.P, E.F, E.G, E.H, E.K, E.L] loop
         if not O.Is_Finite (X) then
            return (Ok => False, Err => Nonfinite);
         end if;
      end loop;
      return (Ok => True, Value => E);
   end Checked;
   procedure Frame (H, K : Real; Fhat, Ghat : out Ty.Vector) is
      Inverse : constant Real := 1.0 / (1.0 + H * H + K * K);
   begin
      Fhat := V.Scale (Inverse, [1.0 - K * K + H * H, 2.0 * H * K, -2.0 * K]);
      Ghat := V.Scale (Inverse, [2.0 * H * K, 1.0 + K * K - H * H, 2.0 * H]);
   end Frame;
   function Wrap_Positive (X : Real) return Real is
      Angle : constant Real := O.Atan2 (O.Sin (X), O.Cos (X));
      B : constant Real := (if Angle < 0.0 then Angle + Tau else Angle);
   begin
      return (if B >= Tau then 0.0 else abs B);
   end Wrap_Positive;
   function Wrap_Signed (X : Real) return Real is
      Angle : constant Real := O.Atan2 (O.Sin (X), O.Cos (X));
   begin
      return (if Angle <= -Pi then Pi else Angle);
   end Wrap_Signed;
   function Equinoctial_To_State
     (Elements : Ty.Equinoctial; Mu : Real) return State_Result
   is
      C : Check := Check_Elements (Elements);
      E : Ty.Equinoctial renames Elements;
      Cl, Sl, W : Real;
      Fhat, Ghat, Pos, Vel : Ty.Vector;
   begin
      if C.Ok then C := Positive ("mu", Mu); end if;
      if not C.Ok then return (Ok => False, Err => C.Err); end if;
      Cl := O.Cos (E.L); Sl := O.Sin (E.L);
      W := 1.0 + E.F * Cl + E.G * Sl;
      if W <= 0.0 then
         return (Ok => False, Err => No_Value_Error
                   ("no point of the conic at this longitude"));
      end if;
      Frame (E.H, E.K, Fhat, Ghat);
      Pos := V.Scale (E.P / W, V.Add (V.Scale (Cl, Fhat), V.Scale (Sl, Ghat)));
      Vel := V.Scale (O.Sqrt (Mu / E.P),
                      V.Add (V.Scale (-(E.G + Sl), Fhat),
                             V.Scale (E.F + Cl, Ghat)));
      for X of Pos loop
         if not O.Is_Finite (X) then return (False, Nonfinite); end if;
      end loop;
      for X of Vel loop
         if not O.Is_Finite (X) then return (False, Nonfinite); end if;
      end loop;
      return (Ok => True, Value => (Pos, Vel));
   end Equinoctial_To_State;
   function State_To_Equinoctial
     (State : Ty.State; Mu : Real) return Equinoctial_Result
   is
      C : Check;
      Rn, Hn, Den, H, K, Angle, L : Real;
      Hv, Fhat, Ghat, Ev : Ty.Vector;
   begin
      for X of State.R loop
         C := Finite ("r", X);
         if not C.Ok then return (False, C.Err); end if;
      end loop;
      Rn := V.Norm (State.R);
      if Rn = 0.0 then
         return (False, Invalid_Input_Error ("r", "must be nonzero"));
      end if;
      for X of State.V loop
         C := Finite ("v", X);
         if not C.Ok then return (False, C.Err); end if;
      end loop;
      C := Positive ("mu", Mu);
      if not C.Ok then return (False, C.Err); end if;
      Hv := V.Cross (State.R, State.V); Hn := V.Norm (Hv);
      if Hn = 0.0 then
         return (False, No_Value_Error ("radial motion has no orbital frame"));
      end if;
      Den := (if Hv (3) >= 0.0 then Hn + Hv (3)
              else (Hv (1) * Hv (1) + Hv (2) * Hv (2)) / (Hn - Hv (3)));
      if Den = 0.0 then
         return (False, No_Value_Error
        ("inclination pi has no equinoctial frame"));
      end if;
      H := -Hv (2) / Den; K := Hv (1) / Den;
      Frame (H, K, Fhat, Ghat);
      Ev := V.Sub (V.Scale (1.0 / Mu, V.Cross (State.V, Hv)),
                   V.Scale (1.0 / Rn, State.R));
      Angle := O.Atan2 (V.Dot (State.R, Ghat), V.Dot (State.R, Fhat));
      L := (if Angle < 0.0 then Angle + Tau else Angle);
      return Checked ((Hn * Hn / Mu, V.Dot (Ev, Fhat), V.Dot (Ev, Ghat),
                       H, K, (if L >= Tau then 0.0 else abs L)));
   end State_To_Equinoctial;
   function Classical_To_Equinoctial
     (Elements : Ty.Classical) return Equinoctial_Result
   is
      E : Ty.Classical renames Elements;
      C : Check := Positive ("p", E.P);
      T, Lp : Real;
   begin
      if not C.Ok then return (False, C.Err); end if;
      if not (O.Is_Finite (E.E) and then E.E >= 0.0) then
         return (False, Invalid_Input_Error ("e",
        "must be finite and at least 0"));
      end if;
      if not (O.Is_Finite (E.I) and then E.I >= 0.0
              and then Long_Float (E.I) <= Pi_64)
      then
         return (False, Invalid_Input_Error ("i",
        "must be finite and in [0, pi]"));
      end if;
      C := Finite ("raan", E.Raan);
      if C.Ok then C := Finite ("argp", E.Argp); end if;
      if C.Ok then C := Finite ("nu", E.Nu); end if;
      if not C.Ok then return (False, C.Err); end if;
      T := O.Tan (E.I * 0.5); Lp := E.Argp + E.Raan;
      return Checked ((E.P, E.E * O.Cos (Lp), E.E * O.Sin (Lp),
                       T * O.Cos (E.Raan), T * O.Sin (E.Raan),
                       E.Raan + E.Argp + E.Nu));
   end Classical_To_Equinoctial;
   function Equinoctial_To_Classical
     (Elements : Ty.Equinoctial) return Classical_Result
   is
      C : constant Check := Check_Elements (Elements);
      E, T, Raan, Lp : Real;
   begin
      if not C.Ok then return (False, C.Err); end if;
      E := O.Hypot (Elements.F, Elements.G);
      if not O.Is_Finite (E) then return (False, Nonfinite); end if;
      T := O.Hypot (Elements.H, Elements.K);
      Raan := (if T = 0.0 then 0.0 else
                 Wrap_Positive (O.Atan2 (Elements.K, Elements.H)));
      Lp := (if E = 0.0 then 0.0 else O.Atan2 (Elements.G, Elements.F));
      return (True, (Elements.P, E, 2.0 * O.Atan (T), Raan,
                     Wrap_Positive (Lp - Raan), Wrap_Signed (Elements.L -
        Lp)));
   end Equinoctial_To_Classical;
   function Longitude_E (F, G : Real; Name : String; Angle : Real) return
        Result is
      C : Check := Finite ("f", F);
      E : Real;
   begin
      if C.Ok then C := Finite ("g", G); end if;
      if not C.Ok then return (False, C.Err); end if;
      E := O.Hypot (F, G);
      if not (O.Is_Finite (E) and then E >= 0.0 and then E < 1.0) then
         return (False, Invalid_Input_Error
                   ("e", "must be finite, at least 0 and less than 1"));
      end if;
      C := Finite (Name, Angle);
      return (if C.Ok then (True, E) else (False, C.Err));
   end Longitude_E;
   function Mean_Longitude_From_True (F, G, True_Longitude : Real) return
        Result is
      E : constant Result := Longitude_E (F, G, "true_longitude",
        True_Longitude);
      L, S, Sl, Cl, Big_F : Real;
   begin
      if not E.Ok then return E; end if;
      L := Wrap_Positive (True_Longitude);
      if E.Value = 0.0 then return (True, L); end if;
      S := O.Sqrt ((1.0 - E.Value) * (1.0 + E.Value));
      Sl := O.Sin (L); Cl := O.Cos (L);
      Big_F := L + 2.0 * O.Atan2 (G * Cl - F * Sl, 1.0 + S + F * Cl + G * Sl);
      return (True, Wrap_Positive (Big_F - F * O.Sin (Big_F) + G * O.Cos
        (Big_F)));
   end Mean_Longitude_From_True;
   function Eccentric_Longitude_From_Mean
     (F, G, Mean_Longitude : Real) return Result
   is
      E : constant Result := Longitude_E (F, G, "mean_longitude",
        Mean_Longitude);
      Mean, Low, High, Ecc, S, C, Residual, Derivative, Step, Next : Real;
   begin
      if not E.Ok then return E; end if;
      Mean := Wrap_Positive (Mean_Longitude);
      if E.Value = 0.0 then return (True, Mean); end if;
      Low := Mean - E.Value; High := Mean + E.Value; Ecc := Mean;
      for Iteration in 1 .. 100 loop
         S := O.Sin (Ecc); C := O.Cos (Ecc);
         Residual := (Ecc - Mean) - F * S + G * C;
         if Residual = 0.0 then return (True, Wrap_Positive (Ecc)); end if;
         if Residual < 0.0 then Low := Ecc; else High := Ecc; end if;
         Derivative := 1.0 - F * C - G * S;
         Step := Residual / Derivative;
         if abs Step <= 2.0 * O.Epsilon * abs Ecc then
            return (True, Wrap_Positive (Ecc));
         end if;
         Next := Ecc - Step;
         Ecc := (if Next > Low and then Next < High then Next
                 else Low + (High - Low) * 0.5);
      end loop;
      return (False, No_Convergence_Error
                ("equinoctial Kepler equation did not converge in 100 steps"));
   end Eccentric_Longitude_From_Mean;
   function True_Longitude_From_Mean (F, G, Mean_Longitude : Real) return
        Result is
      Ecc : constant Result := Eccentric_Longitude_From_Mean (F, G,
        Mean_Longitude);
      E, Lp : Real;
      Nu : A.Result;
   begin
      if not Ecc.Ok then return Ecc; end if;
      E := O.Hypot (F, G);
      if E = 0.0 then return Ecc; end if;
      Lp := O.Atan2 (G, F);
      Nu := A.True_From_Eccentric (Ecc.Value - Lp, E);
      return (if Nu.Ok then (True, Wrap_Positive (Nu.Value + Lp))
              else (False, Nu.Err));
   end True_Longitude_From_Mean;
end Ricemath_Orbit.Equinoctial;
