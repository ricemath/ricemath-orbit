with Ada.Numerics;
with Ricemath_Orbit.Float_Ops;

package body Ricemath_Orbit.Anomaly with SPARK_Mode => Off is

   package Ops is new Ricemath_Orbit.Float_Ops (Real);
   use type U.Note_Kind;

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

   --  Measured overloads (derivatives written here, not taken from C).

   function Inputs2
     (N1 : String; A : Measured; N2 : String; B : Measured;
      Corr : U.Correlation) return U.Input_Set is
     (Count => 2,
      Names => [1 => To_Text (N1), 2 => To_Text (N2), others => <>],
      Values => [1 => A.Value, 2 => B.Value, others => 0.0],
      Std_Dev => [1 => A.Std_Dev, 2 => B.Std_Dev, others => 0.0],
      Ranges => [others => <>],
      Corr => Corr);

   function Measured_Call
     (Plain : Result; S0 : U.Input_Set; D1, D2 : Real;
      E_Range : Boolean; Extra : U.Note := (others => <>))
      return U.Propagated
   is
      S : U.Input_Set := S0;
      C : U.Propagated;
      W : U.Note;
   begin
      if not Plain.Ok then
         return (Ok => False, Err => Plain.Err);
      end if;
      if E_Range then
         S.Ranges (2) :=
           (Lo => 0.0, Hi => 1.0, Has_Lo => True, Has_Hi => True);
      else
         S.Ranges (2) :=
           (Lo => 1.0, Hi => 0.0, Has_Lo => True, Has_Hi => False);
      end if;
      C := U.Check (S);
      if not C.Ok then
         return C;
      end if;
      W := U.Note_Of (C.Item);
      if W.Kind = U.None then
         W := Extra;
      end if;
      return U.Make (Plain.Value, [1 => D1, 2 => D2, others => 0.0], S, W);
   end Measured_Call;

   function True_From_Eccentric
     (Eccentric_Anomaly, E : Measured; Corr : U.Correlation := U.Identity)
      return U.Propagated
   is
      S : constant U.Input_Set :=
        Inputs2 ("eccentric_anomaly", Eccentric_Anomaly, "e", E, Corr);
      C : constant U.Propagated := U.Check (S);
      X : constant Real := Eccentric_Anomaly.Value;
      Ec : constant Real := E.Value;
   begin
      if not C.Ok then
         return C;
      end if;
      declare
         P : constant Result := True_From_Eccentric (X, Ec);
         Q : constant Real := Ops.Sqrt ((1.0 - Ec) * (1.0 + Ec));
         D : constant Real := 1.0 - Ec * Ops.Cos (X);
      begin
         return Measured_Call (P, S, Q / D, Ops.Sin (X) / (D * Q), True);
      end;
   end True_From_Eccentric;

   function Eccentric_From_True
     (True_Anomaly, E : Measured; Corr : U.Correlation := U.Identity)
      return U.Propagated
   is
      S : constant U.Input_Set :=
        Inputs2 ("true_anomaly", True_Anomaly, "e", E, Corr);
      C : constant U.Propagated := U.Check (S);
      X : constant Real := True_Anomaly.Value;
      Ec : constant Real := E.Value;
   begin
      if not C.Ok then
         return C;
      end if;
      declare
         P : constant Result := Eccentric_From_True (X, Ec);
         Q : constant Real := Ops.Sqrt ((1.0 - Ec) * (1.0 + Ec));
         D : constant Real := 1.0 + Ec * Ops.Cos (X);
      begin
         return Measured_Call (P, S, Q / D, -Ops.Sin (X) / (Q * D), True);
      end;
   end Eccentric_From_True;

   function Mean_From_Eccentric
     (Eccentric_Anomaly, E : Measured; Corr : U.Correlation := U.Identity)
      return U.Propagated
   is
      S : constant U.Input_Set :=
        Inputs2 ("eccentric_anomaly", Eccentric_Anomaly, "e", E, Corr);
      C : constant U.Propagated := U.Check (S);
      X : constant Real := Eccentric_Anomaly.Value;
      Ec : constant Real := E.Value;
   begin
      if not C.Ok then
         return C;
      end if;
      declare
         P : constant Result := Mean_From_Eccentric (X, Ec);
      begin
         return Measured_Call
           (P, S, 1.0 - Ec * Ops.Cos (X), -Ops.Sin (X), True);
      end;
   end Mean_From_Eccentric;

   function True_From_Hyperbolic
     (Hyperbolic_Anomaly, E : Measured; Corr : U.Correlation := U.Identity)
      return U.Propagated
   is
      S : constant U.Input_Set :=
        Inputs2 ("hyperbolic_anomaly", Hyperbolic_Anomaly, "e", E, Corr);
      C : constant U.Propagated := U.Check (S);
      X : constant Real := Hyperbolic_Anomaly.Value;
      Ec : constant Real := E.Value;
   begin
      if not C.Ok then
         return C;
      end if;
      declare
         P : constant Result := True_From_Hyperbolic (X, Ec);
         Q : constant Real := Ops.Sqrt ((Ec - 1.0) * (Ec + 1.0));
         D : constant Real := Ec * Ops.Cosh (X) - 1.0;
      begin
         return Measured_Call (P, S, Q / D, -Ops.Sinh (X) / (D * Q), False);
      end;
   end True_From_Hyperbolic;

   function Hyperbolic_From_True
     (True_Anomaly, E : Measured; Corr : U.Correlation := U.Identity)
      return U.Propagated
   is
      S : constant U.Input_Set :=
        Inputs2 ("true_anomaly", True_Anomaly, "e", E, Corr);
      C : constant U.Propagated := U.Check (S);
      X : constant Real := True_Anomaly.Value;
      Ec : constant Real := E.Value;
   begin
      if not C.Ok then
         return C;
      end if;
      declare
         P  : constant Result := Hyperbolic_From_True (X, Ec);
         Q  : constant Real := Ops.Sqrt ((Ec - 1.0) * (Ec + 1.0));
         V  : constant Real := (if P.Ok then P.Value else 0.0);
         Edge : constant Real :=
           (if Ec > 1.0 then Ops.Acos (-1.0 / Ec) else 0.0);
         Ex : constant U.Note :=
           (if Ops.Abs_Of (X) + 2.0 * True_Anomaly.Std_Dev >= Edge
            then (Kind => U.Near_Limit, Info => To_Text ("true_anomaly"))
            else (others => <>));
      begin
         return Measured_Call
           (P, S, (Ec * Ops.Cosh (V) - 1.0) / Q, Ops.Sinh (V) / (Q * Q),
            False, Ex);
      end;
   end Hyperbolic_From_True;

   function Mean_From_Hyperbolic
     (Hyperbolic_Anomaly, E : Measured; Corr : U.Correlation := U.Identity)
      return U.Propagated
   is
      S : constant U.Input_Set :=
        Inputs2 ("hyperbolic_anomaly", Hyperbolic_Anomaly, "e", E, Corr);
      C : constant U.Propagated := U.Check (S);
      X : constant Real := Hyperbolic_Anomaly.Value;
      Ec : constant Real := E.Value;
   begin
      if not C.Ok then
         return C;
      end if;
      declare
         P : constant Result := Mean_From_Hyperbolic (X, Ec);
      begin
         return Measured_Call
           (P, S, Ec * Ops.Cosh (X) - 1.0, Ops.Sinh (X), False);
      end;
   end Mean_From_Hyperbolic;

end Ricemath_Orbit.Anomaly;
