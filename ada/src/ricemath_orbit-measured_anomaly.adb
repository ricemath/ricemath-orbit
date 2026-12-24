with Ricemath_Orbit.Float_Ops;

package body Ricemath_Orbit.Measured_Anomaly with SPARK_Mode => Off is

   package Ops is new Ricemath_Orbit.Float_Ops (Real);
   use type U.Note_Kind;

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
     (Plain : A.Result; S0 : U.Input_Set; D1, D2 : Real;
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
         P : constant A.Result := A.True_From_Eccentric (X, Ec);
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
         P : constant A.Result := A.Eccentric_From_True (X, Ec);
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
         P : constant A.Result := A.Mean_From_Eccentric (X, Ec);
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
         P : constant A.Result := A.True_From_Hyperbolic (X, Ec);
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
         P  : constant A.Result := A.Hyperbolic_From_True (X, Ec);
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
         P : constant A.Result := A.Mean_From_Hyperbolic (X, Ec);
      begin
         return Measured_Call
           (P, S, Ec * Ops.Cosh (X) - 1.0, Ops.Sinh (X), False);
      end;
   end Mean_From_Hyperbolic;

end Ricemath_Orbit.Measured_Anomaly;
