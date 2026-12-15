with Ada.Numerics;
with Ricemath_Orbit.Float_Ops;

package body Ricemath_Orbit.J2 with SPARK_Mode => Off is

   package Ops is new Ricemath_Orbit.Float_Ops (Real);

   Tau : constant Real := Real (2.0 * Ada.Numerics.Pi);

   function Fail (E : Ricemath_Orbit.Error) return Result is
     (Ok => False, Err => E);

   function Fail (E : Ricemath_Orbit.Error) return Rates_Result is
     (Ok => False, Err => E);

   function Value (V : Real) return Result is
     (if Ops.Is_Finite (V) then (Ok => True, Value => V)
      else Fail (No_Value_Error
                   ("the result is not a finite value of the type")));

   function Positive_Check (Name : String; V : Real) return Result is
     (if Ops.Is_Finite (V) and then V > 0.0 then (Ok => True, Value => 0.0)
      else Fail (Invalid_Input_Error
                   (Name, "must be finite and greater than 0")));

   function Finite_Check (Name : String; V : Real) return Result is
     (if Ops.Is_Finite (V) then (Ok => True, Value => 0.0)
      else Fail (Invalid_Input_Error (Name, "must be finite")));

   function Elliptic_Check (E : Real) return Result is
     (if Ops.Is_Finite (E) and then E >= 0.0 and then E < 1.0
      then (Ok => True, Value => 0.0)
      else Fail (Invalid_Input_Error
                   ("e", "must be finite, at least 0 and less than 1")));

   function Inclination_Check (I : Real) return Result is
     (if Ops.Is_Finite (I) and then I >= 0.0
        and then Long_Float (I) <= Ada.Numerics.Pi
      then (Ok => True, Value => 0.0)
      else Fail (Invalid_Input_Error ("i", "must be finite and in [0, pi]")));

   procedure Factors (A, E, Mu, J2, R_Eq : Real; N, K, Eta : out Real) is
      Gap : constant Real := 1.0 - E;
      Sum : constant Real := 1.0 + E;
      P   : constant Real := A * Gap * Sum;
      Q   : constant Real := R_Eq / P;
   begin
      N := Ops.Sqrt (Mu / A) / A;
      K := 3.0 * N * J2 * Q * Q / 2.0;
      Eta := Ops.Sqrt (Gap * Sum);
   end Factors;

   function J2_Rates (A, E, I, Mu, J2, R_Eq : Real) return Rates_Result is
      C : Result := Positive_Check ("a", A);
      N, K, Eta, Cs, C2 : Real;
      Rd, Ad, Md : Result;
   begin
      if C.Ok then C := Elliptic_Check (E); end if;
      if C.Ok then C := Inclination_Check (I); end if;
      if C.Ok then C := Positive_Check ("mu", Mu); end if;
      if C.Ok then C := Finite_Check ("j2", J2); end if;
      if C.Ok then C := Positive_Check ("r_eq", R_Eq); end if;
      if not C.Ok then
         return Fail (C.Err);
      end if;
      Factors (A, E, Mu, J2, R_Eq, N, K, Eta);
      Cs := Ops.Cos (I);
      C2 := Cs * Cs;
      Rd := Value (-K * Cs);
      Ad := Value (K * (5.0 * C2 - 1.0) / 2.0);
      Md := Value (N + K * Eta * (3.0 * C2 - 1.0) / 2.0);
      if not Rd.Ok then return Fail (Rd.Err); end if;
      if not Ad.Ok then return Fail (Ad.Err); end if;
      if not Md.Ok then return Fail (Md.Err); end if;
      return (Ok => True,
              Rates => (Raan_Dot => Rd.Value, Argp_Dot => Ad.Value,
                        Mean_Anomaly_Dot => Md.Value));
   end J2_Rates;

   function Sun_Synchronous_Inclination
     (A, E, Raan_Dot, Mu, J2, R_Eq : Real) return Result
   is
      C : Result := Positive_Check ("a", A);
      N, K, Eta, Cs : Real;
   begin
      if C.Ok then C := Elliptic_Check (E); end if;
      if C.Ok then C := Finite_Check ("raan_dot", Raan_Dot); end if;
      if C.Ok then C := Positive_Check ("mu", Mu); end if;
      if C.Ok then C := Finite_Check ("j2", J2); end if;
      if C.Ok then C := Positive_Check ("r_eq", R_Eq); end if;
      if not C.Ok then
         return C;
      end if;
      Factors (A, E, Mu, J2, R_Eq, N, K, Eta);
      if K = 0.0 then
         return Fail (No_Value_Error ("K is zero"));
      end if;
      Cs := -Raan_Dot / K;
      if Ops.Abs_Of (Cs) > 1.0 then
         return Fail (No_Value_Error ("no inclination has this nodal rate"));
      end if;
      return Value (Ops.Acos (Cs));
   end Sun_Synchronous_Inclination;

   function Nodal_Period (A, E, I, Mu, J2, R_Eq : Real) return Result is
      R : constant Rates_Result := J2_Rates (A, E, I, Mu, J2, R_Eq);
   begin
      if not R.Ok then
         return Fail (R.Err);
      end if;
      declare
         Rate : constant Real :=
           R.Rates.Mean_Anomaly_Dot + R.Rates.Argp_Dot;
      begin
         if Rate > 0.0 then
            return Value (Tau / Rate);
         end if;
         return Fail (No_Value_Error
           ("the rate of the argument of latitude is not positive"));
      end;
   end Nodal_Period;

   function Apsidal_Period (A, E, I, Mu, J2, R_Eq : Real) return Result is
      R : constant Rates_Result := J2_Rates (A, E, I, Mu, J2, R_Eq);
   begin
      if not R.Ok then
         return Fail (R.Err);
      end if;
      declare
         Rate : constant Real := Ops.Abs_Of (R.Rates.Argp_Dot);
      begin
         if Rate > 0.0 then
            return Value (Tau / Rate);
         end if;
         return Fail (No_Value_Error ("the periapsis does not turn"));
      end;
   end Apsidal_Period;

   function Sun_Synchronous_Semi_Major_Axis
     (E, I, Raan_Dot, Mu, J2, R_Eq : Real) return Result
   is
      C : Result := Elliptic_Check (E);
      Eta2, Top : Real;
      Base : Result;
   begin
      if C.Ok then C := Inclination_Check (I); end if;
      if C.Ok then C := Finite_Check ("raan_dot", Raan_Dot); end if;
      if C.Ok then C := Positive_Check ("mu", Mu); end if;
      if C.Ok then C := Finite_Check ("j2", J2); end if;
      if C.Ok then C := Positive_Check ("r_eq", R_Eq); end if;
      if not C.Ok then
         return C;
      end if;
      if Raan_Dot = 0.0 then
         return Fail (No_Value_Error ("raan_dot is zero"));
      end if;
      Eta2 := (1.0 - E) * (1.0 + E);
      Top := -3.0 * Ops.Sqrt (Mu) * J2 * R_Eq * R_Eq * Ops.Cos (I) / 2.0;
      Base := Value (Top / (Eta2 * Eta2 * Raan_Dot));
      if not Base.Ok then
         return Base;
      end if;
      if Base.Value > 0.0 then
         return Value (Ops.Exp (Ops.Ln (Base.Value) * 2.0 / 7.0));
      end if;
      return Fail (No_Value_Error ("no axis has this nodal rate"));
   end Sun_Synchronous_Semi_Major_Axis;

end Ricemath_Orbit.J2;
