with Ada.Numerics;
with Ricemath_Orbit.Float_Ops;

package body Ricemath_Orbit.Low_Thrust with SPARK_Mode => Off is

   use type Interfaces.Unsigned_32;

   package Ops is new Ricemath_Orbit.Float_Ops (Real);

   Pi : constant Real := Real (Ada.Numerics.Pi);

   function Fail (E : Ricemath_Orbit.Error) return Result is
     (Ok => False, Err => E);

   function Value (V : Real) return Result is
     (if Ops.Is_Finite (V) then (Ok => True, Value => V)
      else Fail (No_Value_Error
                   ("the result is not a finite value of the type")));

   function Positive (Name : String; V : Real) return Boolean is
     (Ops.Is_Finite (V) and then V > 0.0);

   function Positive_Error (Name : String) return Ricemath_Orbit.Error is
     (Invalid_Input_Error (Name, "must be finite and greater than 0"));

   function Edelbaum_Check (V0, Vf, Di : Real) return Result is
     (if not Positive ("v0", V0) then Fail (Positive_Error ("v0"))
      elsif not Positive ("vf", Vf) then Fail (Positive_Error ("vf"))
      elsif not (Ops.Is_Finite (Di) and then Di >= 0.0 and then Di <= 2.0)
      then Fail (Invalid_Input_Error ("di", "must be finite and in [0, 2] rad"))
      else (Ok => True, Value => 0.0));

   function Edelbaum_Delta_V (V0, Vf, Di : Real) return Result is
      C : constant Result := Edelbaum_Check (V0, Vf, Di);
   begin
      if not C.Ok then
         return C;
      end if;
      return Value (Ops.Hypot
                      (V0 - Vf,
                       2.0 * Ops.Sqrt (V0 * Vf) * Ops.Sin (Pi * Di / 4.0)));
   end Edelbaum_Delta_V;

   function Edelbaum_Start_Yaw (V0, Vf, Di : Real) return Result is
      C : constant Result := Edelbaum_Check (V0, Vf, Di);
      Angle : Real;
   begin
      if not C.Ok then
         return C;
      end if;
      Angle := Pi * Di * 0.5;
      return Value (Ops.Atan2 (Ops.Sin (Angle), V0 / Vf - Ops.Cos (Angle)));
   end Edelbaum_Start_Yaw;

   function Constant_Acceleration_Time (Dv, A : Real) return Result is
   begin
      if not (Ops.Is_Finite (Dv) and then Dv >= 0.0) then
         return Fail (Invalid_Input_Error
                        ("dv", "must be finite and at least 0"));
      elsif not Positive ("a", A) then
         return Fail (Positive_Error ("a"));
      end if;
      return Value (Dv / A);
   end Constant_Acceleration_Time;

   function Oberth_Excess_Speed (V_Inf, Dv, Rp, Mu : Real) return Result is
      Escape, Periapsis, E : Real;
   begin
      if not (Ops.Is_Finite (V_Inf) and then V_Inf >= 0.0) then
         return Fail (Invalid_Input_Error
                        ("v_inf", "must be finite and at least 0"));
      elsif not Ops.Is_Finite (Dv) then
         return Fail (Invalid_Input_Error ("dv", "must be finite"));
      elsif not Positive ("rp", Rp) then
         return Fail (Positive_Error ("rp"));
      elsif not Positive ("mu", Mu) then
         return Fail (Positive_Error ("mu"));
      end if;
      Escape := Ops.Sqrt (2.0 * Mu / Rp);
      Periapsis := Ops.Hypot (V_Inf, Escape);
      E := V_Inf * (V_Inf / (Periapsis + Escape)) + Dv;
      if E < 0.0 then
         return Fail (No_Value_Error ("the orbit stays bound after the burn"));
      end if;
      return Value (Ops.Sqrt (E * (Periapsis + Dv + Escape)));
   end Oberth_Excess_Speed;

   function Ground_Track_Shift (Period, Omega : Real) return Result is
   begin
      if not Positive ("period", Period) then
         return Fail (Positive_Error ("period"));
      elsif not Ops.Is_Finite (Omega) then
         return Fail (Invalid_Input_Error ("omega", "must be finite"));
      end if;
      return Value (-(Omega * Period));
   end Ground_Track_Shift;

   function Repeat_Ground_Track_Semi_Major_Axis
     (Revs, Days : Interfaces.Unsigned_32; Omega, Mu : Real) return Result
   is
      Ratio : Real;
   begin
      if Revs = 0 then
         return Fail (Invalid_Input_Error ("revs", "must be greater than 0"));
      elsif Days = 0 then
         return Fail (Invalid_Input_Error ("days", "must be greater than 0"));
      elsif not Positive ("omega", Omega) then
         return Fail (Positive_Error ("omega"));
      elsif not Positive ("mu", Mu) then
         return Fail (Positive_Error ("mu"));
      end if;
      Ratio := Real (Days) / (Omega * Real (Revs));
      return Value (Ops.Cbrt (Mu * Ratio * Ratio));
   end Repeat_Ground_Track_Semi_Major_Axis;

end Ricemath_Orbit.Low_Thrust;
