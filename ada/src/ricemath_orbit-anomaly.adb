with Ada.Numerics;
with Ricemath_Orbit.Float_Ops;

package body Ricemath_Orbit.Anomaly with SPARK_Mode => Off is

   package Ops is new Ricemath_Orbit.Float_Ops (Real);

   Pi : constant Real := Real (Ada.Numerics.Pi);

   function Fail (E : Ricemath_Orbit.Error) return Result is
     (Ok => False, Err => E);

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

   function Finite_Value (V : Real) return Result is
     (if Ops.Is_Finite (V) then (Ok => True, Value => V)
      else Fail (No_Value_Error
                   ("the result is not a finite value of the type")));

   procedure Beta (E : Real; B, One_Minus_B : out Real) is
      One_Minus_E : constant Real := 1.0 - E;
      S           : constant Real := Ops.Sqrt (One_Minus_E * (1.0 + E));
      D           : constant Real := 1.0 + S;
   begin
      B := E / D;
      One_Minus_B := (One_Minus_E + S) / D;
   end Beta;

   function Odd_Tail (X, Sign : Real) return Real is
      X2   : constant Real := Sign * X * X;
      Term : Real := X * X * X / 6.0;
      Sum  : Real := Term;
   begin
      for K in 2 .. 10 loop
         Term := Term * X2 / Real (2 * K * (2 * K + 1));
         Sum := Sum + Term;
      end loop;
      return Sum;
   end Odd_Tail;

   function True_From_Eccentric (Eccentric_Anomaly, E : Real) return Result is
      C : Result := Finite_Check ("eccentric_anomaly", Eccentric_Anomaly);
      B, One_Minus_B, Half, Den : Real;
   begin
      if not C.Ok then
         return C;
      end if;
      C := Elliptic_Check (E);
      if not C.Ok then
         return C;
      end if;
      Beta (E, B, One_Minus_B);
      Half := Ops.Sin (Eccentric_Anomaly * 0.5);
      Den := One_Minus_B + 2.0 * B * Half * Half;
      return Finite_Value
        (Eccentric_Anomaly
         + 2.0 * Ops.Atan2 (B * Ops.Sin (Eccentric_Anomaly), Den));
   end True_From_Eccentric;

   function Eccentric_From_True (True_Anomaly, E : Real) return Result is
      C : Result := Finite_Check ("true_anomaly", True_Anomaly);
      B, One_Minus_B, Half, Den : Real;
   begin
      if not C.Ok then
         return C;
      end if;
      C := Elliptic_Check (E);
      if not C.Ok then
         return C;
      end if;
      Beta (E, B, One_Minus_B);
      Half := Ops.Cos (True_Anomaly * 0.5);
      Den := One_Minus_B + 2.0 * B * Half * Half;
      return Finite_Value
        (True_Anomaly - 2.0 * Ops.Atan2 (B * Ops.Sin (True_Anomaly), Den));
   end Eccentric_From_True;

   function Mean_From_Eccentric (Eccentric_Anomaly, E : Real) return Result is
      C : Result := Finite_Check ("eccentric_anomaly", Eccentric_Anomaly);
   begin
      if not C.Ok then
         return C;
      end if;
      C := Elliptic_Check (E);
      if not C.Ok then
         return C;
      end if;
      if Ops.Abs_Of (Eccentric_Anomaly) <= 1.0 then
         return Finite_Value
           ((1.0 - E) * Eccentric_Anomaly
            + E * Odd_Tail (Eccentric_Anomaly, -1.0));
      end if;
      return Finite_Value
        (Eccentric_Anomaly - E * Ops.Sin (Eccentric_Anomaly));
   end Mean_From_Eccentric;

   function True_From_Hyperbolic
     (Hyperbolic_Anomaly, E : Real) return Result is
      C : Result := Finite_Check ("hyperbolic_anomaly", Hyperbolic_Anomaly);
      Y : Real;
   begin
      if not C.Ok then
         return C;
      end if;
      C := Hyperbolic_Check (E);
      if not C.Ok then
         return C;
      end if;
      Y := Ops.Sqrt (E + 1.0) * Ops.Tanh (Hyperbolic_Anomaly * 0.5);
      return Finite_Value (2.0 * Ops.Atan2 (Y, Ops.Sqrt (E - 1.0)));
   end True_From_Hyperbolic;

   function Hyperbolic_From_True (True_Anomaly, E : Real) return Result is
      C : Result := Finite_Check ("true_anomaly", True_Anomaly);
      X : Real;
   begin
      if not C.Ok then
         return C;
      end if;
      C := Hyperbolic_Check (E);
      if not C.Ok then
         return C;
      end if;
      if Ops.Abs_Of (True_Anomaly) >= Pi then
         return Fail (No_Value_Error
                        ("the true anomaly is at or beyond an asymptote"));
      end if;
      X := Ops.Sqrt (E - 1.0) * Ops.Tan (True_Anomaly * 0.5)
           / Ops.Sqrt (E + 1.0);
      if Ops.Abs_Of (X) >= 1.0 then
         return Fail (No_Value_Error
                        ("the true anomaly is at or beyond an asymptote"));
      end if;
      return Finite_Value (2.0 * Ops.Atanh (X));
   end Hyperbolic_From_True;

   function Mean_From_Hyperbolic
     (Hyperbolic_Anomaly, E : Real) return Result is
      C : Result := Finite_Check ("hyperbolic_anomaly", Hyperbolic_Anomaly);
      H : constant Real := Hyperbolic_Anomaly;
   begin
      if not C.Ok then
         return C;
      end if;
      C := Hyperbolic_Check (E);
      if not C.Ok then
         return C;
      end if;
      if Ops.Abs_Of (H) <= 1.0 then
         return Finite_Value ((E - 1.0) * H + E * Odd_Tail (H, 1.0));
      end if;
      return Finite_Value (E * Ops.Sinh (H) - H);
   end Mean_From_Hyperbolic;

end Ricemath_Orbit.Anomaly;
