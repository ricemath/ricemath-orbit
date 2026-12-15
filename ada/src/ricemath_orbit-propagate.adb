with Ricemath_Orbit.Float_Ops;
with Ricemath_Orbit.Vector;
with Ricemath_Orbit.Stumpff;
with Ricemath_Orbit.J2;
with Ricemath_Orbit.Anomaly;
with Ricemath_Orbit.Kepler;
package body Ricemath_Orbit.Propagate with SPARK_Mode => Off is
   package O is new Ricemath_Orbit.Float_Ops (Real);
   package V is new Ricemath_Orbit.Vector (Real, Ty);
   package S is new Ricemath_Orbit.Stumpff (Real);
   package J is new Ricemath_Orbit.J2 (Real, Ty);
   package A is new Ricemath_Orbit.Anomaly (Real);
   package K is new Ricemath_Orbit.Kepler (Real);
   Pi64 : constant Long_Float := 3.141592653589793;
   Tau64 : constant Long_Float := 6.283185307179586;
   Pi : constant Real := Real (Pi64);
   Tau : constant Real := Real (Tau64);
   type Coeff is record
      R0, Rv_Over_Sqrt_Mu, Alpha, Target, Neg_Dt : Real;
   end record;
   type Pair (Ok : Boolean := True) is record
      case Ok is
         when True => X, Y : Real := 0.0;
         when False => Err : Error;
      end case;
   end record;
   function Finite (Name : String; X : Real) return Result is
     (if O.Is_Finite (X) then (True, X)
      else (False, Invalid_Input_Error (Name, "must be finite")));
   function Positive (Name : String; X : Real) return Result is
     (if O.Is_Finite (X) and then X > 0.0 then (True, X)
      else (False, Invalid_Input_Error
        (Name, "must be finite and greater than 0")));
   function Value (X : Real) return Result is
     (if O.Is_Finite (X) then (True, X)
      else (False, No_Value_Error
        ("the result is not a finite value of the type")));
   function All_Finite (X : Ty.Vector) return Boolean is
     (O.Is_Finite (X (1)) and then O.Is_Finite (X (2))
      and then O.Is_Finite (X (3)));
   function Same_Sign (X, Y : Real) return Boolean is
     ((X > 0.0 and then Y > 0.0) or else (X < 0.0 and then Y < 0.0));
   function In_Bracket (X, Lo, Hi : Real) return Boolean is
     (O.Is_Finite (X) and then X >= O.F_Min (Lo, Hi)
      and then X <= O.F_Max (Lo, Hi));
   function Stumpff_Pair (Psi : Real) return Pair is
      C2 : constant S.Result := S.Stumpff_C2 (Psi);
      C3 : S.Result;
   begin
      if C2.Ok then
         C3 := S.Stumpff_C3 (Psi);
         if C3.Ok then
            return (True, C2.Value, C3.Value);
         end if;
      end if;
      return (False, No_Value_Error
        ("a Stumpff function has no finite value"));
   end Stumpff_Pair;
   function Residual (C : Coeff; Chi : Real) return Pair is
      Psi : constant Real := C.Alpha * Chi * Chi;
      St : constant Pair := Stumpff_Pair (Psi);
      Chi2, F, Fp : Real;
   begin
      if not St.Ok then
         return St;
      end if;
      Chi2 := Chi * Chi;
      F := C.Rv_Over_Sqrt_Mu * Chi2 * St.X
        + (1.0 - C.Alpha * C.R0) * Chi2 * Chi * St.Y
        + C.R0 * Chi - C.Target;
      Fp := Chi2 * St.X + C.Rv_Over_Sqrt_Mu * Chi * (1.0 - Psi * St.Y)
        + C.R0 * (1.0 - Psi * St.X);
      return (if O.Is_Finite (F) and then O.Is_Finite (Fp) then (True, F, Fp)
              else (False, No_Value_Error
                ("the universal Kepler function is not finite")));
   end Residual;
   function Open_Bracket (C : Coeff) return Pair is
      Lo : Real := 0.0;
      Hi : Real := C.Target / C.R0;
      Z : Pair;
   begin
      for Step in 1 .. 2000 loop
         if not O.Is_Finite (Hi) or else Hi = 0.0 then
            return (False, No_Value_Error ("the bracket is not finite"));
         end if;
         exit when Residual (C, Hi).Ok;
         Hi := Hi * 0.5;
      end loop;
      for Step in 1 .. 2000 loop
         Z := Residual (C, Hi);
         if not Z.Ok then
            return Z;
         end if;
         if not Same_Sign (Z.X, C.Neg_Dt) then
            return (True, Lo, Hi);
         end if;
         Lo := Hi;
         Hi := Hi * 2.0;
         if not O.Is_Finite (Hi) then
            return (False, No_Value_Error ("the bracket is not finite"));
         end if;
      end loop;
      return (False, No_Value_Error
        ("the universal anomaly bracket did not close"));
   end Open_Bracket;
   function Within_Ulps
     (Step, Chi, Next, Lo, Hi, Factor : Real) return Boolean
   is
      Scale : constant Real := Factor * O.Epsilon;
   begin
      return Step <= Scale * O.F_Max (abs Chi, abs Next)
        or else abs (Hi - Lo) <= Scale * O.F_Max (abs Lo, abs Hi);
   end Within_Ulps;
   function Newton (C : Coeff; Lower, Upper : Real) return Result is
      Lo : Real := Lower;
      Hi : Real := Upper;
      Chi : Real := Hi;
      Older : Real := Hi;
      Bisect : Boolean := False;
      Z, Nz : Pair;
      Proposed, Width_Before, Next, Step : Real;
   begin
      for Iteration in 1 .. 200 loop
         Z := Residual (C, Chi);
         if not Z.Ok then
            return (False, Z.Err);
         end if;
         if Z.X = 0.0 then
            return Value (Chi);
         end if;
         Proposed := Chi - Z.X / Z.Y;
         Width_Before := abs (Hi - Lo);
         Next := (if not Bisect and then In_Bracket (Proposed, Lo, Hi)
                  then Proposed else Lo * 0.5 + Hi * 0.5);
         Step := abs (Next - Chi);
         Nz := Residual (C, Next);
         if not Nz.Ok then
            return (False, Nz.Err);
         end if;
         if Same_Sign (Nz.X, C.Neg_Dt) then
            Lo := Next;
         else
            Hi := Next;
         end if;
         Bisect := not Bisect and then abs (Hi - Lo) > 0.5 * Width_Before;
         if Nz.X = 0.0 or else Within_Ulps (Step, Chi, Next, Lo, Hi, 2.0) then
            return Value (Next);
         end if;
         if Next = Older
           and then Within_Ulps (Step, Chi, Next, Lo, Hi, 256.0)
         then
            return Value ((if abs Z.X <= abs Nz.X then Chi else Next));
         end if;
         Older := Chi;
         Chi := Next;
      end loop;
      return (False, No_Convergence_Error ("universal anomaly"));
   end Newton;
   function Universal_Anomaly (R0, Rv0, Alpha, Dt, Mu : Real) return Result is
      Z : Result := Positive ("r0", R0);
      C : Coeff;
      B : Pair;
      Sqrt_Mu : Real;
   begin
      if Z.Ok then
         Z := Finite ("rv0", Rv0);
      end if;
      if Z.Ok then
         Z := Finite ("alpha", Alpha);
      end if;
      if Z.Ok then
         Z := Finite ("dt", Dt);
      end if;
      if Z.Ok then
         Z := Positive ("mu", Mu);
      end if;
      if not Z.Ok then
         return Z;
      end if;
      if Dt = 0.0 then
         return (True, 0.0);
      end if;
      Sqrt_Mu := O.Sqrt (Mu);
      C := (R0, Rv0 / Sqrt_Mu, Alpha, Sqrt_Mu * Dt, -Dt);
      if not O.Is_Finite (C.Rv_Over_Sqrt_Mu)
        or else not O.Is_Finite (C.Target)
      then
         return (False, No_Value_Error
           ("the universal anomaly scale is not finite"));
      end if;
      B := Open_Bracket (C);
      return (if B.Ok then Newton (C, B.X, B.Y) else (False, B.Err));
   end Universal_Anomaly;
   function New_State
     (State : Ty.State; R0, Mu, Dt : Real) return State_Result
   is
      Sqrt_Mu : constant Real := O.Sqrt (Mu);
      Rv0 : constant Real := V.Dot (State.R, State.V);
      Alpha : constant Real := 2.0 / R0 - V.Dot (State.V, State.V) / Mu;
      Chi : Result;
      St : Pair;
      Psi, Chi2, F, G, N, Fdot, Gdot : Real;
      R1, V1 : Ty.Vector;
   begin
      if not O.Is_Finite (Alpha) then
         return (False, No_Value_Error
           ("alpha is not a finite value of the type"));
      end if;
      Chi := Universal_Anomaly (R0, Rv0, Alpha, Dt, Mu);
      if not Chi.Ok then
         return (False, Chi.Err);
      end if;
      Psi := Alpha * Chi.Value * Chi.Value;
      St := Stumpff_Pair (Psi);
      if not St.Ok then
         return (False, St.Err);
      end if;
      Chi2 := Chi.Value * Chi.Value;
      F := 1.0 - Chi2 * St.X / R0;
      G := Chi.Value * (R0 * (1.0 - Psi * St.Y)
        + (Rv0 / Sqrt_Mu) * Chi.Value * St.X) / Sqrt_Mu;
      R1 := V.Add (V.Scale (F, State.R), V.Scale (G, State.V));
      N := V.Norm (R1);
      if not O.Is_Finite (N) or else N <= 0.0 then
         return (False, No_Value_Error
           ("the propagated radius is not finite and greater than 0"));
      end if;
      Fdot := Sqrt_Mu * Chi.Value * (Psi * St.Y - 1.0) / (R0 * N);
      Gdot := 1.0 - Chi2 * St.X / N;
      V1 := V.Add (V.Scale (Fdot, State.R), V.Scale (Gdot, State.V));
      if not All_Finite (R1) or else not All_Finite (V1) then
         return (False, Value (O.Infinity).Err);
      end if;
      return (True, (R1, V1));
   end New_State;
   function Propagate (State : Ty.State; Dt, Mu : Real) return State_Result is
      R0 : Real;
      Z : Result;
   begin
      if not All_Finite (State.R) then
         return (False, Invalid_Input_Error ("r", "must be finite"));
      end if;
      R0 := V.Norm (State.R);
      if R0 = 0.0 then
         return (False, Invalid_Input_Error
           ("r", "must not be the zero vector"));
      end if;
      if not All_Finite (State.V) then
         return (False, Invalid_Input_Error ("v", "must be finite"));
      end if;
      Z := Finite ("dt", Dt);
      if Z.Ok then
         Z := Positive ("mu", Mu);
      end if;
      if not Z.Ok then
         return (False, Z.Err);
      end if;
      return (if Dt = 0.0 then (True, State)
              else New_State (State, R0, Mu, Dt));
   end Propagate;
   function Signed_Angle (Angle : Real) return Result is
      Wrapped : Real :=
        (if abs Angle > 1.0 / O.Epsilon
         then O.Atan2 (O.Sin (Angle), O.Cos (Angle))
         else Angle - Tau * O.Round (Angle / Tau));
   begin
      if not O.Is_Finite (Wrapped) then
         return Value (Wrapped);
      end if;
      if Wrapped <= -Pi then
         Wrapped := Wrapped + Tau;
      elsif Wrapped > Pi then
         Wrapped := Wrapped - Tau;
      end if;
      return Value (Wrapped);
   end Signed_Angle;
   function Advance (Angle, Rate, Dt : Real; Positive_Range : Boolean)
     return Result
   is
      Z : Result := Value (Rate * Dt);
      X : Real;
   begin
      if Z.Ok then
         Z := Value (Angle + Z.Value);
      end if;
      if Z.Ok then
         Z := Signed_Angle (Z.Value);
      end if;
      if Z.Ok and then Positive_Range then
         X := Z.Value + (if Z.Value < 0.0 then Tau else 0.0);
         return (True, (if X >= Tau then 0.0 else X));
      end if;
      return Z;
   end Advance;
   function Check_Secular (E : Ty.Classical; Dt, Mu, J2, R_Eq : Real)
     return Result
   is
      Z : Result := Positive ("p", E.P);
   begin
      if Z.Ok then
         if not (O.Is_Finite (E.E) and then E.E >= 0.0 and then E.E < 1.0) then
            return (False, Invalid_Input_Error
              ("e", "must be finite, at least 0 and less than 1"));
         end if;
         if not (O.Is_Finite (E.I) and then E.I >= 0.0
                 and then Long_Float (E.I) <= Pi64)
         then
            return (False, Invalid_Input_Error
              ("i", "must be finite and in [0, pi]"));
         end if;
         Z := Finite ("raan", E.Raan);
      end if;
      if Z.Ok then
         Z := Finite ("argp", E.Argp);
      end if;
      if Z.Ok then
         Z := Finite ("nu", E.Nu);
      end if;
      if Z.Ok then
         Z := Finite ("dt", Dt);
      end if;
      if Z.Ok then
         Z := Positive ("mu", Mu);
      end if;
      if Z.Ok then
         Z := Finite ("j2", J2);
      end if;
      if Z.Ok then
         Z := Positive ("r_eq", R_Eq);
      end if;
      return Z;
   end Check_Secular;
   function Propagate_J2_Secular
     (Elements : Ty.Classical; Dt, Mu, J2, R_Eq : Real) return Classical_Result
   is
      Z : Result := Check_Secular (Elements, Dt, Mu, J2, R_Eq);
      Rates : J.Rates_Result;
      Ecc, Mean : A.Result;
      Nu : K.Result;
      Out_Elements : Ty.Classical := Elements;
   begin
      if not Z.Ok then
         return (False, Z.Err);
      end if;
      Z := Value (Elements.P / ((1.0 - Elements.E) * (1.0 + Elements.E)));
      if not Z.Ok then
         return (False, Z.Err);
      end if;
      Rates := J.J2_Rates (Z.Value, Elements.E, Elements.I, Mu, J2, R_Eq);
      if not Rates.Ok then
         return (False, Rates.Err);
      end if;
      Ecc := A.Eccentric_From_True (Elements.Nu, Elements.E);
      if not Ecc.Ok then
         return (False, Ecc.Err);
      end if;
      Mean := A.Mean_From_Eccentric (Ecc.Value, Elements.E);
      if not Mean.Ok then
         return (False, Mean.Err);
      end if;
      Z := Advance (Mean.Value, Rates.Rates.Mean_Anomaly_Dot, Dt, False);
      if not Z.Ok then
         return (False, Z.Err);
      end if;
      for Field in 1 .. 3 loop
         if Field = 1 then
            Nu := (True, Z.Value);
            Z := Advance (Elements.Raan, Rates.Rates.Raan_Dot, Dt, True);
            if Z.Ok then
               Out_Elements.Raan := Z.Value;
            end if;
         elsif Field = 2 then
            Z := Advance (Elements.Argp, Rates.Rates.Argp_Dot, Dt, True);
            if Z.Ok then
               Out_Elements.Argp := Z.Value;
            end if;
         else
            Nu := K.True_From_Mean (Nu.Value, Elements.E);
            Z := (if Nu.Ok then Signed_Angle (Nu.Value) else (False, Nu.Err));
            if Z.Ok then
               Out_Elements.Nu := Z.Value;
            end if;
         end if;
         if not Z.Ok then
            return (False, Z.Err);
         end if;
      end loop;
      return (True, Out_Elements);
   end Propagate_J2_Secular;
end Ricemath_Orbit.Propagate;
