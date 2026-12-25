with Ricemath_Orbit.Float_Ops;

package body Ricemath_Orbit.Covariance with SPARK_Mode => Off is

   package Ops is new Ricemath_Orbit.Float_Ops (Real);

   Series_Terms : constant := 24;

   type Grad is array (1 .. 6) of Real;

   type Dual is record
      V : Real := 0.0;
      G : Grad := [others => 0.0];
   end record;

   function Const (V : Real) return Dual is (V => V, G => [others => 0.0]);

   function Var (V : Real; I : Positive) return Dual is
      D : Dual := Const (V);
   begin
      D.G (I) := 1.0;
      return D;
   end Var;

   function "+" (A, B : Dual) return Dual is
      D : Dual := (V => A.V + B.V, G => A.G);
   begin
      for I in Grad'Range loop
         D.G (I) := A.G (I) + B.G (I);
      end loop;
      return D;
   end "+";

   function "-" (A, B : Dual) return Dual is
      D : Dual := (V => A.V - B.V, G => A.G);
   begin
      for I in Grad'Range loop
         D.G (I) := A.G (I) - B.G (I);
      end loop;
      return D;
   end "-";

   function "*" (A, B : Dual) return Dual is
      D : Dual := (V => A.V * B.V, G => A.G);
   begin
      for I in Grad'Range loop
         D.G (I) := A.G (I) * B.V + A.V * B.G (I);
      end loop;
      return D;
   end "*";

   function "/" (A, B : Dual) return Dual is
      Q : constant Real := A.V / B.V;
      D : Dual := (V => Q, G => A.G);
   begin
      for I in Grad'Range loop
         D.G (I) := (A.G (I) - Q * B.G (I)) / B.V;
      end loop;
      return D;
   end "/";

   function Root (A : Dual) return Dual is
      R : constant Real := Ops.Sqrt (A.V);
      D : Dual := (V => R, G => A.G);
   begin
      for I in Grad'Range loop
         if A.G (I) /= 0.0 then
            D.G (I) := A.G (I) * (0.5 / R);
         end if;
      end loop;
      return D;
   end Root;

   function Scale (A : Dual; S : Real) return Dual is
      D : Dual := A;
   begin
      for I in Grad'Range loop
         D.G (I) := A.G (I) * S;
      end loop;
      return D;
   end Scale;

   function Fail (E : Error) return Matrix_Result is (Ok => False, Err => E);

   function Slope_Series (First : Positive; Psi : Real) return Real is
      Term : Real := 1.0;
      Sum : Real;
      A : Real;
   begin
      for I in 1 .. First loop
         Term := Term / Real (I);
      end loop;
      Sum := Term;
      for J in 0 .. Series_Terms - 1 loop
         A := Real (First + 2 * J + 1);
         Term := -Term * Psi / (A * (A + 1.0));
         Sum := Sum + Term * Real (J + 2);
      end loop;
      return -Sum;
   end Slope_Series;

   procedure Stumpff_D
     (Psi : Dual; C2, C3 : out Dual; Ok : out Boolean)
   is
      V2 : constant St.Result := St.Stumpff_C2 (Psi.V);
      V3 : constant St.Result := St.Stumpff_C3 (Psi.V);
      S2, S3, D : Real;
   begin
      C2 := Const (0.0);
      C3 := Const (0.0);
      Ok := V2.Ok and then V3.Ok;
      if not Ok then
         return;
      end if;
      if Ops.Abs_Of (Psi.V) < 1.0 then
         S2 := Slope_Series (4, Psi.V);
         S3 := Slope_Series (5, Psi.V);
      else
         D := 2.0 * Psi.V;
         S2 := (1.0 - Psi.V * V3.Value - 2.0 * V2.Value) / D;
         S3 := (V2.Value - 3.0 * V3.Value) / D;
      end if;
      C2 := (V => V2.Value, G => Scale (Psi, S2).G);
      C3 := (V => V3.Value, G => Scale (Psi, S3).G);
   end Stumpff_D;

   function Parts_Check (Name : String; V : Ty.Vector) return Boolean is
     (for all X of V => Ops.Is_Finite (X));

   function State_Transition_Matrix
     (State : Ty.State; Dt, Mu : Real) return Matrix_Result
   is
      X : constant Dual := Var (State.R (1), 1);
      Y : constant Dual := Var (State.R (2), 2);
      Z : constant Dual := Var (State.R (3), 3);
      Vx : constant Dual := Var (State.V (1), 4);
      Vy : constant Dual := Var (State.V (2), 5);
      Vz : constant Dual := Var (State.V (3), 6);
      One : constant Dual := Const (1.0);
      R0, Rv, V2, Alpha, Chi_C, Psi_C, C2, C3, Chi, Psi, F_P, F, G : Dual;
      Rx, Ry, Rz, N, Fdot, Gdot, Chi_Sq : Dual;
      Sqmu, F_Chi : Real;
      Anom : Pr.Result;
      Ok : Boolean;
      Out_D : array (1 .. 6) of Dual;
      M : Matrix6;
   begin
      if not Parts_Check ("r", State.R) then
         return Fail (Invalid_Input_Error ("r", "must be finite"));
      end if;
      if State.R (1) = 0.0 and then State.R (2) = 0.0
        and then State.R (3) = 0.0
      then
         return Fail (Invalid_Input_Error
                        ("r", "must not be the zero vector"));
      end if;
      if not Parts_Check ("v", State.V) then
         return Fail (Invalid_Input_Error ("v", "must be finite"));
      end if;
      if not Ops.Is_Finite (Dt) then
         return Fail (Invalid_Input_Error ("dt", "must be finite"));
      end if;
      if not (Ops.Is_Finite (Mu) and then Mu > 0.0) then
         return Fail (Invalid_Input_Error
                        ("mu", "must be finite and greater than 0"));
      end if;
      R0 := Root (X * X + Y * Y + Z * Z);
      Rv := X * Vx + Y * Vy + Z * Vz;
      V2 := Vx * Vx + Vy * Vy + Vz * Vz;
      Alpha := Const (2.0) / R0 - V2 / Const (Mu);
      Sqmu := Ops.Sqrt (Mu);
      Anom := Pr.Universal_Anomaly (R0.V, Rv.V, Alpha.V, Dt, Mu);
      if not Anom.Ok then
         return Fail (Anom.Err);
      end if;
      Chi_C := Const (Anom.Value);
      Psi_C := Alpha * Chi_C * Chi_C;
      Stumpff_D (Psi_C, C2, C3, Ok);
      if not Ok then
         return Fail (No_Value_Error
                        ("a Stumpff function has no finite value"));
      end if;
      F_P := Rv / Const (Sqmu) * Chi_C * Chi_C * C2
        + (One - Alpha * R0) * Chi_C * Chi_C * Chi_C * C3
        + R0 * Chi_C - Const (Sqmu * Dt);
      F_Chi := Anom.Value * Anom.Value * C2.V
        + Rv.V / Sqmu * Anom.Value * (1.0 - Psi_C.V * C3.V)
        + R0.V * (1.0 - Psi_C.V * C2.V);
      if not (Ops.Is_Finite (F_Chi) and then F_Chi > 0.0) then
         return Fail (No_Value_Error
                        ("the universal Kepler slope is not positive"));
      end if;
      Chi := (V => Anom.Value, G => Scale (F_P, -1.0 / F_Chi).G);
      Psi := Alpha * Chi * Chi;
      Stumpff_D (Psi, C2, C3, Ok);
      if not Ok then
         return Fail (No_Value_Error
                        ("a Stumpff function has no finite value"));
      end if;
      Chi_Sq := Chi * Chi;
      F := One - Chi_Sq * C2 / R0;
      G := Chi * (R0 * (One - Psi * C3) + Rv / Const (Sqmu) * Chi * C2)
        / Const (Sqmu);
      Rx := F * X + G * Vx;
      Ry := F * Y + G * Vy;
      Rz := F * Z + G * Vz;
      N := Root (Rx * Rx + Ry * Ry + Rz * Rz);
      Fdot := Const (Sqmu) * Chi * (Psi * C3 - One) / (R0 * N);
      Gdot := One - Chi_Sq * C2 / N;
      Out_D := [Rx, Ry, Rz, Fdot * X + Gdot * Vx, Fdot * Y + Gdot * Vy,
                Fdot * Z + Gdot * Vz];
      for I in 1 .. 6 loop
         for J in 1 .. 6 loop
            if not Ops.Is_Finite (Out_D (I).G (J)) then
               return Fail (No_Value_Error
                              ("the transition matrix is not finite"));
            end if;
            M (I, J) := Out_D (I).G (J);
         end loop;
      end loop;
      return (Ok => True, Value => M);
   end State_Transition_Matrix;

   function Check_Covariance
     (Name : String; P : Matrix6) return Matrix_Result
   is
      Tol : constant Real := 64.0 * Ops.Epsilon;
      Reason : constant String := "must be finite with no negative diagonal";
   begin
      for I in 1 .. 6 loop
         if not Ops.Is_Finite (P (I, I)) or else P (I, I) < 0.0 then
            return Fail (Invalid_Input_Error (Name, Reason));
         end if;
         for J in 1 .. I - 1 loop
            if not Ops.Is_Finite (P (I, J))
              or else not Ops.Is_Finite (P (J, I))
            then
               return Fail (Invalid_Input_Error (Name, Reason));
            end if;
            if Ops.Abs_Of (P (I, J) - P (J, I))
              > Tol * (Ops.Abs_Of (P (I, J)) + Ops.Abs_Of (P (J, I)))
            then
               return Fail (Invalid_Input_Error (Name, "must be symmetric"));
            end if;
         end loop;
      end loop;
      return (Ok => True, Value => P);
   end Check_Covariance;

   function Up (S : Matrix6; I, J : Positive) return Real is
     (if I <= J then S (I, J) else S (J, I));

   function Congruence (M, S : Matrix6) return Matrix6 is
      A, O : Matrix6 := [others => [others => 0.0]];
      Sum : Real;
   begin
      for I in 1 .. 6 loop
         for J in 1 .. 6 loop
            Sum := 0.0;
            for K in 1 .. 6 loop
               Sum := Sum + M (I, K) * Up (S, K, J);
            end loop;
            A (I, J) := Sum;
         end loop;
      end loop;
      for I in 1 .. 6 loop
         for J in I .. 6 loop
            Sum := 0.0;
            for K in 1 .. 6 loop
               Sum := Sum + A (I, K) * M (J, K);
            end loop;
            O (I, J) := Sum;
            O (J, I) := Sum;
         end loop;
      end loop;
      return O;
   end Congruence;

   function Finite (M : Matrix6) return Matrix_Result is
   begin
      for I in 1 .. 6 loop
         for J in 1 .. 6 loop
            if not Ops.Is_Finite (M (I, J)) then
               return Fail (No_Value_Error
                              ("the result is not a finite value of the type"));
            end if;
         end loop;
      end loop;
      return (Ok => True, Value => M);
   end Finite;

   function Propagate_Covariance
     (State : Ty.State; Cov : Matrix6; Dt, Mu : Real) return Matrix_Result
   is
      M : constant Matrix_Result := State_Transition_Matrix (State, Dt, Mu);
      C : Matrix_Result;
   begin
      if not M.Ok then
         return M;
      end if;
      C := Check_Covariance ("cov", Cov);
      if not C.Ok then
         return C;
      end if;
      return Finite (Congruence (M.Value, Cov));
   end Propagate_Covariance;

   function Propagate_Covariance_With_Noise
     (State : Ty.State; Cov, Noise : Matrix6; Dt, Mu : Real)
      return Matrix_Result
   is
      M : constant Matrix_Result := State_Transition_Matrix (State, Dt, Mu);
      C : Matrix_Result;
      Out_M : Matrix6;
   begin
      if not M.Ok then
         return M;
      end if;
      C := Check_Covariance ("cov", Cov);
      if C.Ok then
         C := Check_Covariance ("noise", Noise);
      end if;
      if not C.Ok then
         return C;
      end if;
      Out_M := Congruence (M.Value, Cov);
      for I in 1 .. 6 loop
         for J in 1 .. 6 loop
            Out_M (I, J) := Out_M (I, J) + Up (Noise, I, J);
         end loop;
      end loop;
      return Finite (Out_M);
   end Propagate_Covariance_With_Noise;

end Ricemath_Orbit.Covariance;
