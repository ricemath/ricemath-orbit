with Ada.Numerics;
with Ricemath_Orbit.Float_Ops;

package body Ricemath_Orbit.Maneuver with SPARK_Mode => Off is

   use type Interfaces.Unsigned_32;

   package Ops is new Ricemath_Orbit.Float_Ops (Real);

   Pi  : constant Real := Real (Ada.Numerics.Pi);
   Tau : constant Real := Real (2.0 * Ada.Numerics.Pi);

   function Fail (E : Ricemath_Orbit.Error) return Result is
     (Ok => False, Err => E);

   function Value (V : Real) return Result is
     (if Ops.Is_Finite (V) then (Ok => True, Value => V)
      else Fail (No_Value_Error
                   ("the result is not a finite value of the type")));

   function Positive_Check (Name : String; V : Real) return Result is
     (if Ops.Is_Finite (V) and then V > 0.0 then (Ok => True, Value => 0.0)
      else Fail (Invalid_Input_Error
                   (Name, "must be finite and greater than 0")));

   function Speed_Check (Name : String; V : Real) return Result is
     (if Ops.Is_Finite (V) and then V >= 0.0 then (Ok => True, Value => 0.0)
      else Fail (Invalid_Input_Error (Name, "must be finite and at least 0")));

   function Angle_Check (Angle : Real) return Result is
     (if Ops.Is_Finite (Angle) and then Angle >= 0.0
        and then Long_Float (Angle) <= Ada.Numerics.Pi
      then (Ok => True, Value => 0.0)
      else Fail (Invalid_Input_Error
                   ("angle", "must be finite and in [0, pi]")));

   function Half_Period (A, Mu : Real) return Real is
     (Pi * A * Ops.Sqrt (A / Mu));

   function Hohmann (R1, R2, Mu : Real) return Hohmann_Result is
      C : Result := Positive_Check ("r1", R1);
      S, D, Q_To, Q_From, Dv1, Dv2, Tof : Real;
      V1, V2, V3 : Result;
   begin
      if C.Ok then C := Positive_Check ("r2", R2); end if;
      if C.Ok then C := Positive_Check ("mu", Mu); end if;
      if not C.Ok then
         return (Ok => False, Err => C.Err);
      end if;
      S := R1 + R2;
      D := (R2 - R1) / S;
      Q_To := Ops.Sqrt (2.0 * R2 / S);
      Q_From := Ops.Sqrt (2.0 * R1 / S);
      Dv1 := Ops.Sqrt (Mu / R1) * D / (Q_To + 1.0);
      Dv2 := Ops.Sqrt (Mu / R2) * D / (1.0 + Q_From);
      Tof := Half_Period (S * 0.5, Mu);
      V1 := Value (Dv1);
      V2 := Value (Dv2);
      V3 := Value (Tof);
      if not V1.Ok then return (Ok => False, Err => V1.Err); end if;
      if not V2.Ok then return (Ok => False, Err => V2.Err); end if;
      if not V3.Ok then return (Ok => False, Err => V3.Err); end if;
      return (Ok => True,
              Transfer => (Dv1 => V1.Value, Dv2 => V2.Value, Tof => V3.Value));
   end Hohmann;

   function Bielliptic (R1, Rb, R2, Mu : Real) return Bi_Elliptic_Result is
      C : Result := Positive_Check ("r1", R1);
      S, D, Q_To, X, Y, Gap, Q_Rb, A1, A2 : Real;
      Dv1, Dv2, Dv3, Tof : Real;
      V1, V2, V3, V4 : Result;
   begin
      if C.Ok then C := Positive_Check ("rb", Rb); end if;
      if C.Ok then C := Positive_Check ("r2", R2); end if;
      if C.Ok then C := Positive_Check ("mu", Mu); end if;
      if not C.Ok then
         return (Ok => False, Err => C.Err);
      end if;
      if Rb < Ops.F_Max (R1, R2) then
         return (Ok => False, Err => Invalid_Input_Error
                   ("rb", "must be at least the larger of r1 and r2"));
      end if;
      S := R1 + Rb;
      D := (Rb - R1) / S;
      Q_To := Ops.Sqrt (2.0 * Rb / S);
      Dv1 := Ops.Sqrt (Mu / R1) * D / (Q_To + 1.0);
      X := R2 / (R2 + Rb);
      Y := R1 / (R1 + Rb);
      Gap := Rb * (R2 - R1) / ((R2 + Rb) * (R1 + Rb));
      Dv2 := Ops.Sqrt (2.0 * Mu / Rb) * Gap / (Ops.Sqrt (X) + Ops.Sqrt (Y));
      Q_Rb := Ops.Sqrt (2.0 * Rb / (R2 + Rb));
      Dv3 := -(Ops.Sqrt (Mu / R2) * (Rb - R2) / (R2 + Rb) / (1.0 + Q_Rb));
      A1 := (R1 + Rb) * 0.5;
      A2 := (R2 + Rb) * 0.5;
      Tof := Pi * (A1 * Ops.Sqrt (A1 / Mu) + A2 * Ops.Sqrt (A2 / Mu));
      V1 := Value (Dv1);
      V2 := Value (Dv2);
      V3 := Value (Dv3);
      V4 := Value (Tof);
      if not V1.Ok then return (Ok => False, Err => V1.Err); end if;
      if not V2.Ok then return (Ok => False, Err => V2.Err); end if;
      if not V3.Ok then return (Ok => False, Err => V3.Err); end if;
      if not V4.Ok then return (Ok => False, Err => V4.Err); end if;
      return (Ok => True,
              Transfer => (Dv1 => V1.Value, Dv2 => V2.Value,
                           Dv3 => V3.Value, Tof => V4.Value));
   end Bielliptic;

   function Plane_Change (V, Angle : Real) return Result is
      C : Result := Speed_Check ("v", V);
   begin
      if C.Ok then C := Angle_Check (Angle); end if;
      if not C.Ok then
         return C;
      end if;
      return Value (2.0 * V * Ops.Sin (Angle * 0.5));
   end Plane_Change;

   function Combined_Plane_Change (V1, V2, Angle : Real) return Result is
      C : Result := Speed_Check ("v1", V1);
      Lateral : Real;
   begin
      if C.Ok then C := Speed_Check ("v2", V2); end if;
      if C.Ok then C := Angle_Check (Angle); end if;
      if not C.Ok then
         return C;
      end if;
      Lateral := 2.0 * Ops.Sqrt (V1 * V2) * Ops.Sin (Angle * 0.5);
      return Value (Ops.Hypot (V1 - V2, Lateral));
   end Combined_Plane_Change;

   function Departure_Delta_V (R, V_Inf, Mu : Real) return Result is
      C : Result := Positive_Check ("r", R);
      Circular, Hyperbolic, Ratio : Real;
   begin
      if C.Ok then C := Speed_Check ("v_inf", V_Inf); end if;
      if C.Ok then C := Positive_Check ("mu", Mu); end if;
      if not C.Ok then
         return C;
      end if;
      Circular := Ops.Sqrt (Mu / R);
      Hyperbolic := Ops.Hypot (V_Inf, Ops.Sqrt (2.0) * Circular);
      Ratio := Circular / Hyperbolic;
      return Value
        ((V_Inf * (V_Inf / Hyperbolic) + Circular * Ratio) / (1.0 + Ratio));
   end Departure_Delta_V;

   function Phasing
     (R, Phase : Real; Revs : Interfaces.Unsigned_32; Mu : Real)
      return Hohmann_Result
   is
      C : Result := Positive_Check ("r", R);
      Turns, Fraction, Gap, Circular, Dv, Tof : Real;
      V1, V2 : Result;
   begin
      if C.Ok and then (not Ops.Is_Finite (Phase)
                        or else Long_Float (Ops.Abs_Of (Phase))
                                >= 2.0 * Ada.Numerics.Pi)
      then
         C := Fail (Invalid_Input_Error
           ("phase", "must be finite and have magnitude below 2 pi"));
      end if;
      if C.Ok and then Revs = 0 then
         C := Fail (Invalid_Input_Error ("revs", "must be greater than 0"));
      end if;
      if C.Ok then C := Positive_Check ("mu", Mu); end if;
      if not C.Ok then
         return (Ok => False, Err => C.Err);
      end if;
      Turns := Real (Revs / 65_536) * 256.0 * 256.0 + Real (Revs mod 65_536);
      Fraction := -Phase / (Tau * Turns);
      Gap := Ops.Expm1 (-(2.0 / 3.0) * Ops.Ln1p (Fraction));
      if Fraction <= -1.0 or else Gap >= 1.0 then
         return (Ok => False, Err => Invalid_Input_Error
                   ("phase", "period and other apsis must be positive"));
      end if;
      Circular := Ops.Sqrt (Mu / R);
      Dv := Circular * Ops.Abs_Of (Gap) / (Ops.Sqrt (1.0 - Gap) + 1.0);
      Tof := (Tau * Turns - Phase) * R / Circular;
      V1 := Value (Dv);
      V2 := Value (Tof);
      if not V1.Ok then return (Ok => False, Err => V1.Err); end if;
      if not V2.Ok then return (Ok => False, Err => V2.Err); end if;
      return (Ok => True,
              Transfer => (Dv1 => V1.Value, Dv2 => V1.Value, Tof => V2.Value));
   end Phasing;

   function Rendezvous_Phase_Angle (R1, R2, Mu : Real) return Result is
      C : Result := Positive_Check ("r1", R1);
      Offset : Real;
   begin
      if C.Ok then C := Positive_Check ("r2", R2); end if;
      if C.Ok then C := Positive_Check ("mu", Mu); end if;
      if not C.Ok then
         return C;
      end if;
      Offset := ((R1 - R2) / R2) * 0.5;
      return Value (-Pi * Ops.Expm1 ((1.0 + 0.5) * Ops.Ln1p (Offset)));
   end Rendezvous_Phase_Angle;

end Ricemath_Orbit.Maneuver;
