with Ricemath_Orbit.Float_Ops;

package body Ricemath_Orbit.Three_Body with SPARK_Mode => Off is

   package Ops is new Ricemath_Orbit.Float_Ops (Real);

   Newton_Steps : constant := 200;

   function Fail (E : Error) return Result is (Ok => False, Err => E);

   function Fail_V (E : Error) return Vector_Result is
     (Ok => False, Err => E);

   function Fail_S (E : Error) return State_Result is
     (Ok => False, Err => E);

   function Fail_P (E : Error) return Points_Result is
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

   function Parts_Check (Name : String; V : Ty.Vector) return Result is
   begin
      for X of V loop
         if not Ops.Is_Finite (X) then
            return Fail (Invalid_Input_Error (Name, "must be finite"));
         end if;
      end loop;
      return (Ok => True, Value => 0.0);
   end Parts_Check;

   function M_Check (M : Real) return Result is
     (if Ops.Is_Finite (M) and then M > 0.0 and then M <= 0.5
      then (Ok => True, Value => 0.0)
      else Fail (Invalid_Input_Error
                   ("m", "must be finite, greater than 0 and at most 1/2")));

   procedure Distances
     (R : Ty.Vector; M : Real; R1, R2 : out Real; Ok : out Boolean) is
   begin
      R1 := Ops.Sqrt ((R (1) + M) * (R (1) + M) + R (2) * R (2)
                      + R (3) * R (3));
      R2 := Ops.Sqrt ((R (1) - 1.0 + M) * (R (1) - 1.0 + M) + R (2) * R (2)
                      + R (3) * R (3));
      Ok := R1 > 0.0 and then R2 > 0.0;
   end Distances;

   function Cr3bp_Mass_Ratio (M1, M2 : Real) return Result is
      C : Result := Positive_Check ("m1", M1);
   begin
      if C.Ok then
         C := Positive_Check ("m2", M2);
      end if;
      if not C.Ok then
         return C;
      end if;
      if M2 > M1 then
         return Fail (Invalid_Input_Error ("m2", "must not exceed m1"));
      end if;
      return Value (M2 / (M1 + M2));
   end Cr3bp_Mass_Ratio;

   function Checks (R, V : Ty.Vector; M : Real) return Result is
      C : Result := Parts_Check ("r", R);
   begin
      if C.Ok then
         C := Parts_Check ("v", V);
      end if;
      if C.Ok then
         C := M_Check (M);
      end if;
      return C;
   end Checks;

   function Cr3bp_Acceleration
     (R, V : Ty.Vector; M : Real) return Vector_Result
   is
      C : constant Result := Checks (R, V, M);
      R1, R2, K1, K2 : Real;
      Ok : Boolean;
      Out_V : Ty.Vector;
   begin
      if not C.Ok then
         return Fail_V (C.Err);
      end if;
      Distances (R, M, R1, R2, Ok);
      if not Ok then
         return Fail_V (Invalid_Input_Error ("r", "must not be at a body"));
      end if;
      K1 := (1.0 - M) / (R1 * R1 * R1);
      K2 := M / (R2 * R2 * R2);
      Out_V (1) := 2.0 * V (2) + R (1) - K1 * (R (1) + M)
        - K2 * (R (1) - 1.0 + M);
      Out_V (2) := -2.0 * V (1) + R (2) * (1.0 - K1 - K2);
      Out_V (3) := -R (3) * (K1 + K2);
      for X of Out_V loop
         if not Ops.Is_Finite (X) then
            return Fail_V (No_Value_Error
                             ("the result is not a finite value of the type"));
         end if;
      end loop;
      return (Ok => True, Value => Out_V);
   end Cr3bp_Acceleration;

   function Jacobi_Constant (R, V : Ty.Vector; M : Real) return Result is
      C : constant Result := Checks (R, V, M);
      R1, R2 : Real;
      Ok : Boolean;
   begin
      if not C.Ok then
         return C;
      end if;
      Distances (R, M, R1, R2, Ok);
      if not Ok then
         return Fail (Invalid_Input_Error ("r", "must not be at a body"));
      end if;
      return Value (R (1) * R (1) + R (2) * R (2)
                    + 2.0 * (1.0 - M) / R1 + 2.0 * M / R2
                    - (V (1) * V (1) + V (2) * V (2) + V (3) * V (3)));
   end Jacobi_Constant;

   type Kind is (L1, L2, L3);

   procedure Equation (K : Kind; M, G : Real; F, Fp : out Real) is
      A : constant Real := (if K = L1 then 1.0 - G else 1.0 + G);
   begin
      case K is
         when L1 =>
            F := (1.0 - M - G) - (1.0 - M) / (A * A) + M / (G * G);
            Fp := -1.0 - 2.0 * (1.0 - M) / (A * A * A)
              - 2.0 * M / (G * G * G);
         when L2 =>
            F := (1.0 - M + G) - (1.0 - M) / (A * A) - M / (G * G);
            Fp := 1.0 + 2.0 * (1.0 - M) / (A * A * A)
              + 2.0 * M / (G * G * G);
         when L3 =>
            F := -M - G + (1.0 - M) / (G * G) + M / (A * A);
            Fp := -1.0 - 2.0 * (1.0 - M) / (G * G * G)
              - 2.0 * M / (A * A * A);
      end case;
   end Equation;

   procedure Safe_Newton
     (K : Kind; M, Start : Real; Rising : Boolean; Root : out Real;
      Err : out Error; Ok : out Boolean)
   is
      Lo : Real := 0.0;
      Hi : Real := 1.0;
      G, F, Fp, Nxt, Step : Real;
   begin
      Root := 0.0;
      Err := No_Value_Error ("the collinear equation is not finite");
      Ok := False;
      G := (if Start > Lo and then Start < Hi then Start else (Lo + Hi) * 0.5);
      for Unused in 1 .. Newton_Steps loop
         Equation (K, M, G, F, Fp);
         if not Ops.Is_Finite (F) or else not Ops.Is_Finite (Fp) then
            return;
         end if;
         if F = 0.0 then
            Root := G;
            Ok := True;
            return;
         end if;
         if (F > 0.0) = Rising then
            Hi := G;
         else
            Lo := G;
         end if;
         Nxt := G - F / Fp;
         if not (Nxt > Lo and then Nxt < Hi) then
            Nxt := (Lo + Hi) * 0.5;
         end if;
         Step := Ops.Abs_Of (Nxt - G);
         G := Nxt;
         if Step <= 2.0 * Ops.Epsilon * Ops.Abs_Of (G) then
            Root := G;
            Ok := True;
            return;
         end if;
      end loop;
      Err := No_Convergence_Error
        ("the collinear Lagrange point search did not converge");
   end Safe_Newton;

   function Lagrange_Points (M : Real) return Points_Result is
      C : constant Result := M_Check (M);
      G0 : Real;
      G1, G2, G3 : Real;
      E : Error;
      Ok : Boolean;
      P : Points;
      H : Real;
   begin
      if not C.Ok then
         return Fail_P (C.Err);
      end if;
      G0 := Ops.Cbrt (M * (1.0 / 3.0));
      Safe_Newton (L1, M, G0, False, G1, E, Ok);
      if not Ok then
         return Fail_P (E);
      end if;
      Safe_Newton (L2, M, G0, True, G2, E, Ok);
      if not Ok then
         return Fail_P (E);
      end if;
      Safe_Newton (L3, M, 1.0 - 7.0 / 12.0 * M, False, G3, E, Ok);
      if not Ok then
         return Fail_P (E);
      end if;
      H := Ops.Sqrt (3.0) * 0.5;
      P.L1 := [1.0 - M - G1, 0.0, 0.0];
      P.L2 := [1.0 - M + G2, 0.0, 0.0];
      P.L3 := [-M - G3, 0.0, 0.0];
      P.L4 := [0.5 - M, H, 0.0];
      P.L5 := [0.5 - M, -H, 0.0];
      return (Ok => True, Value => P);
   end Lagrange_Points;

   function Cr3bp_Angular_Rate (Mu_Total, A : Real) return Result is
      C : Result := Positive_Check ("mu_total", Mu_Total);
   begin
      if C.Ok then
         C := Positive_Check ("a", A);
      end if;
      if not C.Ok then
         return C;
      end if;
      return Value (Ops.Sqrt (Mu_Total / (A * A * A)));
   end Cr3bp_Angular_Rate;

   function Scale_State
     (State : Ty.State; A, N : Real; To_Si : Boolean) return State_Result
   is
      C : Result := Positive_Check ("a", A);
      W : constant Real := A * N;
      Z : Ty.State;
   begin
      if C.Ok then
         C := Positive_Check ("n", N);
      end if;
      if C.Ok then
         C := Parts_Check ("state", State.R);
      end if;
      if C.Ok then
         C := Parts_Check ("state", State.V);
      end if;
      if not C.Ok then
         return Fail_S (C.Err);
      end if;
      for I in 1 .. 3 loop
         Z.R (I) := (if To_Si then State.R (I) * A else State.R (I) / A);
         Z.V (I) := (if To_Si then State.V (I) * W else State.V (I) / W);
         if not Ops.Is_Finite (Z.R (I)) or else not Ops.Is_Finite (Z.V (I))
         then
            return Fail_S (No_Value_Error
                             ("the result is not a finite value of the type"));
         end if;
      end loop;
      return (Ok => True, Value => Z);
   end Scale_State;

   function Cr3bp_To_Si (State : Ty.State; A, N : Real) return State_Result is
     (Scale_State (State, A, N, True));

   function Cr3bp_From_Si
     (State : Ty.State; A, N : Real) return State_Result is
     (Scale_State (State, A, N, False));

   function Cr3bp_Time_To_Si (T, N : Real) return Result is
      C : Result := Finite_Check ("t", T);
   begin
      if C.Ok then
         C := Positive_Check ("n", N);
      end if;
      return (if C.Ok then Value (T / N) else C);
   end Cr3bp_Time_To_Si;

   function Cr3bp_Time_From_Si (T, N : Real) return Result is
      C : Result := Finite_Check ("t", T);
   begin
      if C.Ok then
         C := Positive_Check ("n", N);
      end if;
      return (if C.Ok then Value (T * N) else C);
   end Cr3bp_Time_From_Si;

end Ricemath_Orbit.Three_Body;
