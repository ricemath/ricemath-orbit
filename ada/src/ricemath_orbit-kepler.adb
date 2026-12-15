with Ada.Numerics;
with Ricemath_Orbit.Anomaly;
with Ricemath_Orbit.Float_Ops;

package body Ricemath_Orbit.Kepler with SPARK_Mode => Off is

   package Ops is new Ricemath_Orbit.Float_Ops (Real);
   package An is new Ricemath_Orbit.Anomaly (Real);

   Pi        : constant Real := Real (Ada.Numerics.Pi);
   Tau       : constant Real := Real (2.0 * Ada.Numerics.Pi);
   Max_Steps : constant := 100;

   function Fail (E : Ricemath_Orbit.Error) return Result is
     (Ok => False, Err => E);

   function Value (V : Real) return Result is
     (if Ops.Is_Finite (V) then (Ok => True, Value => V)
      else Fail (No_Value_Error
                   ("the result is not a finite value of the type")));

   function Of_An (R : An.Result) return Result is
     (if R.Ok then (Ok => True, Value => R.Value)
      else (Ok => False, Err => R.Err));

   function Finite_Check (Name : String; V : Real) return Result is
     (if Ops.Is_Finite (V) then (Ok => True, Value => 0.0)
      else Fail (Invalid_Input_Error (Name, "must be finite")));

   function Elliptic_Check (E : Real) return Result is
     (if Ops.Is_Finite (E) and then E >= 0.0 and then E < 1.0
      then (Ok => True, Value => 0.0)
      else Fail (Invalid_Input_Error
                   ("e", "must be finite, at least 0 and less than 1")));

   function Hyperbolic_Check (E : Real) return Result is
     (if Ops.Is_Finite (E) and then E > 1.0
      then (Ok => True, Value => 0.0)
      else Fail (Invalid_Input_Error
                   ("e", "must be finite and greater than 1")));

   function Newton (Lo, Hi : Real) return Result is
      L    : Real := Lo;
      H    : Real := Hi;
      X    : Real := Hi;
      Fx   : Real;
      Next : Real;
   begin
      for Step in 1 .. Max_Steps loop
         Fx := F (X);
         if Fx = 0.0 then
            return (Ok => True, Value => X);
         end if;
         if Fx > 0.0 then
            H := X;
         else
            L := X;
         end if;
         Next := X - Fx / Df (X);
         if not (Next >= L and then Next <= H) then
            Next := (L + H) * 0.5;
         end if;
         if Ops.Abs_Of (Next - X) <= 2.0 * Ops.Epsilon * Next then
            return (Ok => True, Value => Next);
         end if;
         X := Next;
      end loop;
      return Fail (No_Convergence_Error
                     ("Kepler's equation: the step limit was reached"));
   end Newton;

   function Eccentric_From_Mean (Mean_Anomaly, E : Real) return Result is
      C     : Result := Finite_Check ("mean_anomaly", Mean_Anomaly);
      Turns, M, Am, Root, Hi, Lo, Cb : Real;

      function Resid (X : Real) return Real is
         V : constant An.Result := An.Mean_From_Eccentric (X, E);
      begin
         return (if V.Ok then V.Value - Am else Real'Last);
      end Resid;

      function Half_Sin (X : Real) return Real is (Ops.Sin (X * 0.5));

      function Deriv (X : Real) return Real is
        ((1.0 - E) + 2.0 * E * Half_Sin (X) * Half_Sin (X));

      function Solve is new Newton (Resid, Deriv);
   begin
      if C.Ok then C := Elliptic_Check (E); end if;
      if not C.Ok then
         return C;
      end if;
      if E = 0.0 then
         return Value (Mean_Anomaly);
      end if;
      Turns := Ops.Round (Mean_Anomaly / Tau);
      M := Mean_Anomaly - Turns * Tau;
      Am := Ops.Abs_Of (M);
      if Am = 0.0 then
         Root := 0.0;
      elsif Am >= Pi then
         Root := Pi;
      else
         Hi := Ops.F_Min (Am + E, Pi);
         Lo := Am;
         Cb := Ops.Cbrt (6.0 * Am);
         if Cb < Hi then
            if Resid (Cb) >= 0.0 then
               Hi := Cb;
            elsif Cb > Lo then
               Lo := Cb;
            end if;
         end if;
         declare
            S : constant Result := Solve (Lo, Hi);
         begin
            if not S.Ok then
               return S;
            end if;
            Root := S.Value;
         end;
      end if;
      return Value (Ops.Copysign (Root, M) + Turns * Tau);
   end Eccentric_From_Mean;

   function Hyperbolic_From_Mean (Mean_Anomaly, E : Real) return Result is
      C  : Result := Finite_Check ("mean_anomaly", Mean_Anomaly);
      Am, Lo, Hi, B : Real;

      function Resid (X : Real) return Real is
         V : constant An.Result := An.Mean_From_Hyperbolic (X, E);
      begin
         return (if V.Ok then V.Value - Am else Real'Last);
      end Resid;

      function Deriv (X : Real) return Real is
         S : constant Real := Ops.Sinh (X * 0.5);
      begin
         return (E - 1.0) + 2.0 * E * S * S;
      end Deriv;

      function Solve is new Newton (Resid, Deriv);
   begin
      if C.Ok then C := Hyperbolic_Check (E); end if;
      if not C.Ok then
         return C;
      end if;
      Am := Ops.Abs_Of (Mean_Anomaly);
      if Am = 0.0 then
         return Value (Mean_Anomaly);
      end if;
      Lo := Ops.Asinh (Am / E);
      Hi := Ops.F_Min (Am / (E - 1.0), Ops.Cbrt (6.0 * Am / E));
      B := Ops.Asinh (2.0 * Am / E);
      if B < Hi and then Resid (B) >= 0.0 then
         Hi := B;
      end if;
      declare
         S : constant Result := Solve (Lo, Hi);
      begin
         if not S.Ok then
            return S;
         end if;
         return Value (Ops.Copysign (S.Value, Mean_Anomaly));
      end;
   end Hyperbolic_From_Mean;

   function True_From_Parabolic_Mean (Mean_Anomaly : Real) return Result is
      C : constant Result := Finite_Check ("mean_anomaly", Mean_Anomaly);
      D : Real;
   begin
      if not C.Ok then
         return C;
      end if;
      D := 2.0 * Ops.Sinh (Ops.Asinh (3.0 * Mean_Anomaly * 0.5) / 3.0);
      return Value (2.0 * Ops.Atan (D));
   end True_From_Parabolic_Mean;

   function Parabolic_Mean_From_True (True_Anomaly : Real) return Result is
      C : constant Result := Finite_Check ("true_anomaly", True_Anomaly);
      A, D : Real;
      Reason : constant String :=
        "the parabola has no point at |true anomaly| >= pi";
   begin
      if not C.Ok then
         return C;
      end if;
      A := Ops.Abs_Of (True_Anomaly);
      if A > Pi then
         return Fail (No_Value_Error (Reason));
      end if;
      D := Ops.Tan (A * 0.5);
      if not Ops.Is_Finite (D) or else D < 0.0 then
         return Fail (No_Value_Error (Reason));
      end if;
      return Value (Ops.Copysign (D * (1.0 + D * D / 3.0), True_Anomaly));
   end Parabolic_Mean_From_True;

   function True_From_Mean (Mean_Anomaly, E : Real) return Result is
      C : constant Result := Finite_Check ("mean_anomaly", Mean_Anomaly);
   begin
      if not C.Ok then
         return C;
      end if;
      if not (Ops.Is_Finite (E) and then E >= 0.0) then
         return Fail (Invalid_Input_Error
                        ("e", "must be finite and at least 0"));
      end if;
      if E < 1.0 then
         declare
            Ecc : constant Result := Eccentric_From_Mean (Mean_Anomaly, E);
         begin
            return (if Ecc.Ok
                    then Of_An (An.True_From_Eccentric (Ecc.Value, E))
                    else Ecc);
         end;
      elsif E = 1.0 then
         return True_From_Parabolic_Mean (Mean_Anomaly);
      else
         declare
            Hyp : constant Result := Hyperbolic_From_Mean (Mean_Anomaly, E);
         begin
            return (if Hyp.Ok
                    then Of_An (An.True_From_Hyperbolic (Hyp.Value, E))
                    else Hyp);
         end;
      end if;
   end True_From_Mean;

   function Check_Conic (P, E, Mu : Real) return Result is
   begin
      if not (Ops.Is_Finite (P) and then P > 0.0) then
         return Fail (Invalid_Input_Error
                        ("p", "must be finite and positive"));
      end if;
      if not (Ops.Is_Finite (E) and then E >= 0.0) then
         return Fail (Invalid_Input_Error
                        ("e", "must be finite and at least 0"));
      end if;
      if not (Ops.Is_Finite (Mu) and then Mu > 0.0) then
         return Fail (Invalid_Input_Error
                        ("mu", "must be finite and positive"));
      end if;
      return (Ok => True, Value => 0.0);
   end Check_Conic;

   type Pair (Ok : Boolean := True) is record
      case Ok is
         when True  => Mean, Motion : Real;
         when False => Err : Ricemath_Orbit.Error;
      end case;
   end record;

   function Mean_And_Motion (P, E, Nu, Mu : Real) return Pair is
      P3 : constant Real := P * P * P;
      Q, N : Real;
      Conv, Mean : Result;
      Nv : Result;
   begin
      if E < 1.0 then
         Q := (1.0 - E) * (1.0 + E);
         Conv := Of_An (An.Eccentric_From_True (Nu, E));
         if not Conv.Ok then return (Ok => False, Err => Conv.Err); end if;
         Mean := Of_An (An.Mean_From_Eccentric (Conv.Value, E));
      elsif E = 1.0 then
         Mean := Parabolic_Mean_From_True (Nu);
         if not Mean.Ok then return (Ok => False, Err => Mean.Err); end if;
         N := 2.0 * Ops.Sqrt (Mu / P3);
         Nv := Value (N);
         if not Nv.Ok then return (Ok => False, Err => Nv.Err); end if;
         return (Ok => True, Mean => Mean.Value, Motion => Nv.Value);
      else
         Q := (E - 1.0) * (E + 1.0);
         Conv := Of_An (An.Hyperbolic_From_True (Nu, E));
         if not Conv.Ok then return (Ok => False, Err => Conv.Err); end if;
         Mean := Of_An (An.Mean_From_Hyperbolic (Conv.Value, E));
      end if;
      if not Mean.Ok then return (Ok => False, Err => Mean.Err); end if;
      Nv := Value (Ops.Sqrt (Mu * Q * Q * Q / P3));
      if not Nv.Ok then return (Ok => False, Err => Nv.Err); end if;
      return (Ok => True, Mean => Mean.Value, Motion => Nv.Value);
   end Mean_And_Motion;

   type Maybe (Found : Boolean := False) is record
      case Found is
         when True  => T : Real;
         when False => null;
      end case;
   end record;

   function Near_Parabolic_Time (P, E, Nu, Mu : Real) return Maybe is
      B : constant Real := 1.0 - E;
      A, Beta, D, X, G, Sum, Power, Kk, Term, Next, T : Real;
   begin
      if B = 0.0 or else Ops.Abs_Of (B) > 1.0 / 64.0 then
         return (Found => False);
      end if;
      A := 1.0 + E;
      Beta := B / A;
      D := Ops.Tan (Nu * 0.5);
      X := D * D;
      G := -Beta * X;
      if not Ops.Is_Finite (G) or else Ops.Abs_Of (G) > 1.0 / 16.0 then
         return (Found => False);
      end if;
      Sum := 0.0;
      Power := D;
      for K in 0 .. Max_Steps - 1 loop
         Kk := Real (K);
         Term := (Kk + 1.0) * Power
                 * (1.0 / (2.0 * Kk + 1.0) + X / (2.0 * Kk + 3.0));
         Next := Sum + Term;
         exit when Next = Sum;
         Sum := Next;
         Power := Power * G;
      end loop;
      T := Ops.Sqrt (P * P * P / Mu) * (2.0 / (A * A)) * Sum;
      return (if Ops.Is_Finite (T) then (Found => True, T => T)
              else (Found => False));
   end Near_Parabolic_Time;

   function Time_Of_Flight (P, E, Nu1, Nu2, Mu : Real) return Result is
      C : Result := Check_Conic (P, E, Mu);
      M1, M2 : Pair;
      T1, T2 : Maybe;
      T, Period, R : Real;
   begin
      if C.Ok then C := Finite_Check ("nu1", Nu1); end if;
      if C.Ok then C := Finite_Check ("nu2", Nu2); end if;
      if not C.Ok then
         return C;
      end if;
      M1 := Mean_And_Motion (P, E, Nu1, Mu);
      if not M1.Ok then return Fail (M1.Err); end if;
      M2 := Mean_And_Motion (P, E, Nu2, Mu);
      if not M2.Ok then return Fail (M2.Err); end if;
      T1 := Near_Parabolic_Time (P, E, Nu1, Mu);
      T2 := Near_Parabolic_Time (P, E, Nu2, Mu);
      if T1.Found and then T2.Found then
         T := T2.T - T1.T;
      else
         T := (M2.Mean - M1.Mean) / M1.Motion;
      end if;
      if E < 1.0 then
         Period := Tau / M1.Motion;
         R := T - Period * Ops.Round (T / Period);
         return Value (if R < 0.0 then R + Period else R);
      end if;
      return Value (T);
   end Time_Of_Flight;

   function True_At_Time (P, E, Nu0, Dt, Mu : Real) return Result is
      C : Result := Check_Conic (P, E, Mu);
      M0 : Pair;
      Nu : Result;
      Wrapped : Real;
   begin
      if C.Ok then C := Finite_Check ("nu0", Nu0); end if;
      if C.Ok then C := Finite_Check ("dt", Dt); end if;
      if not C.Ok then
         return C;
      end if;
      M0 := Mean_And_Motion (P, E, Nu0, Mu);
      if not M0.Ok then return Fail (M0.Err); end if;
      Nu := True_From_Mean (M0.Mean + M0.Motion * Dt, E);
      if not Nu.Ok then
         return Nu;
      end if;
      Wrapped := Nu.Value - Tau * Ops.Round (Nu.Value / Tau);
      return Value (if Wrapped <= -Pi then Wrapped + Tau else Wrapped);
   end True_At_Time;

end Ricemath_Orbit.Kepler;
