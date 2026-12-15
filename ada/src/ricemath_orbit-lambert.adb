with Ada.Numerics;
with Ricemath_Orbit.Float_Ops, Ricemath_Orbit.Vector;
package body Ricemath_Orbit.Lambert with SPARK_Mode => Off is
   package O is new Ricemath_Orbit.Float_Ops (Real);
   package V is new Ricemath_Orbit.Vector (Real, Ty);
   use type Ty.Direction; use type Revolution_Count;
   Pi64 : constant Long_Float := Ada.Numerics.Pi;
   Tau64 : constant Long_Float := 2.0 * Ada.Numerics.Pi;
   Limit : constant Real := 4.0 * Real (Pi64) * Real (Pi64);
   function Value (X : Real) return Result is
     (if O.Is_Finite (X) then (True, X) else (False, No_Value_Error
       ("the result is not a finite value of the type")));
   --  Keep the first error while subsequent arithmetic uses a neutral value.
   function Take (C : in out Result; X : Result) return Real is
   begin
      if C.Ok and then not X.Ok then C := X; end if;
      return (if C.Ok then X.Value else 0.0);
   end Take;
   type Context is record
      C : Result := (True, 0.0);
      N1, N2, Cr_Norm, Product, Half_Cos, A, Y0, Radii, Sqrt_Mu, Tof, Y,
        Semiperimeter, Difference, Chord : Real := 0.0;
      Cr : Ty.Vector := [others => 0.0];
      Short, Multi : Boolean := False;
   end record;
   function Endpoints
     (R1, R2 : Ty.Vector; Tof, Mu : Real; D : Ty.Direction) return Context
   is
      Q : Context;
      type Vectors is array (1 .. 2) of Ty.Vector;
      type Scalars is array (1 .. 2) of Real;
   begin
      for I in 1 .. 2 loop
         if (for some X of Vectors'[R1, R2] (I) => not O.Is_Finite (X))
           or else (for all X of Vectors'[R1, R2] (I) => X = 0.0)
         then Q.C := (False, Invalid_Input_Error
           ((if I = 1 then "r1" else "r2"),
            "must have finite parts and be nonzero")); return Q;
         end if;
      end loop;
      for I in 1 .. 2 loop
         if not O.Is_Finite (Scalars'[Tof, Mu] (I))
           or else Scalars'[Tof, Mu] (I) <= 0.0
         then Q.C := (False, Invalid_Input_Error
           ((if I = 1 then "tof" else "mu"),
            "must be finite and greater than 0")); return Q;
         end if;
      end loop;
      Q.N1 := Take (Q.C, Value (V.Norm (R1)));
      Q.N2 := Take (Q.C, Value (V.Norm (R2))); Q.Cr := V.Cross (R1, R2);
      Q.Cr_Norm := Take (Q.C, Value (V.Norm (Q.Cr)));
      if Q.C.Ok and then Q.Cr_Norm = 0.0 then Q.C := (False,
        No_Value_Error ("collinear positions do not fix a transfer plane"));
      end if;
      Q.Product := Take (Q.C, Value (V.Dot (R1, R2)));
      Q.Short := (Q.Cr (3) >= 0.0) = (D = Ty.Prograde); return Q;
   end Endpoints;
   function Psi_Of (Q : Context; X : Real) return Real is
      H : constant Real := (if Q.Short then O.Asinh (O.Sqrt
        (O.F_Max (Q.Y0 - X, 0.0) / (2.0 * O.Sqrt (2.0) * Q.A))) else 0.0);
   begin return (if Q.Short then -16.0 * H * H else X); end Psi_Of;
   function Sample (Q : in out Context; X : Real) return Real is
      Psi : constant Real := Psi_Of (Q, X);
      C2 : constant Real := Take (Q.C, S.Stumpff_C2 (Psi));
      C3 : constant Real := Take (Q.C, S.Stumpff_C3 (Psi));
      B : constant Real := O.Sqrt (2.0) * Q.A;
      Chi, Time, H, C, Root : Real;
   begin
      if Q.Multi then Q.Y := Q.Radii + Q.A * (Psi * C3 - 1.0)
        / O.Sqrt (C2);
      elsif Q.Short then Q.Y := X;
      else Q.Y := Q.Y0 + B * Psi
        * Take (Q.C, S.Stumpff_C2 (Psi / 4.0)) / 4.0;
      end if;
      Q.Y := Take (Q.C, Value (Q.Y));
      if Q.Y < 0.0 and then not Q.Multi then return -Q.Tof; end if;
      Chi := O.Sqrt (Q.Y / C2);
      if not Q.Multi and then Psi < -1.0 and then Q.A < 0.0 then
         Root := O.Sqrt (-Psi); H := O.Sinh (Root * 0.5);
         C := O.Cosh (Root * 0.5);
         Time := O.Sqrt (Q.Y) * (Q.Radii * (2.0 * H * C - Root)
           + B * (Root * C - 2.0 * H)) / (2.0 * O.Sqrt (2.0) * H * H * H);
      else Time := Chi * Chi * Chi * C3 + Q.A * O.Sqrt (Q.Y);
      end if;
      return Take (Q.C, Value (Time / Q.Sqrt_Mu - Q.Tof));
   end Sample;
   function Slope (Q : in out Context; Psi : Real) return Real is
      C2 : constant Real := Take (Q.C, S.Stumpff_C2 (Psi));
      C3 : constant Real := Take (Q.C, S.Stumpff_C3 (Psi));
      Residual : constant Real := Sample (Q, Psi);
      D2 : constant Real := (1.0 - Psi * C3 - 2.0 * C2) / (2.0 * Psi);
      D3 : constant Real := (C2 - 3.0 * C3) / (2.0 * Psi);
      Dy : constant Real := Q.A * O.Sqrt (C2) / 4.0;
      Chi : constant Real := O.Sqrt (Q.Y / C2);
      pragma Unreferenced (Residual);
   begin return Take (Q.C, Value (Chi * Chi * Chi * (D3 + 3.0 * 0.5 * C3
     * (Dy / Q.Y - D2 / C2)) + Q.A * Dy / (2.0 * O.Sqrt (Q.Y))));
   end Slope;
   --  Bisection serves both the minimum and each monotone multi root.
   procedure Bisect
     (Q : in out Context; Lo, Hi : in out Real; Right, Root : Boolean)
   is
      Mid, R : Real;
   begin
      for I in 1 .. 300 loop
         Mid := Lo + (Hi - Lo) * 0.5;
         if Mid <= Lo or else Mid >= Hi or else not Q.C.Ok then return;
         end if;
         R := (if Root then Sample (Q, Mid) else Slope (Q, Mid));
         if Root and then R = 0.0 then Lo := Mid; Hi := Mid; return; end if;
         if (R < 0.0) = Right then Lo := Mid; else Hi := Mid; end if;
      end loop;
      if Root and then Q.C.Ok then Q.C := (False, No_Convergence_Error
        ("multi-revolution Lambert time equation"));
      end if;
   end Bisect;
   function Solve_Multi
     (Q : in out Context; Revs : Revolution_Count; Right : Boolean)
      return Real
   is
      N : constant Real := Real (Interfaces.Shift_Right (Revs, 16))
        * (Real (65_535) + 1.0) + Real (Revs and 65_535);
      Low : constant Real := Limit * N * N;
      High : constant Real := Limit * (N + 1.0) * (N + 1.0);
      Lo : Real := Low; Hi : Real := High; Minimum, R, A, B : Real;
   begin
      if High - Low <= 16.0 * O.Epsilon * High then Q.C := (False,
        No_Value_Error ("revolution interval is not representable"));
         return 0.0;
      end if;
      Bisect (Q, Lo, Hi, True, False); Minimum := Lo + (Hi - Lo) * 0.5;
      R := Sample (Q, Minimum);
      if R > 0.0 then Q.C := (False, No_Value_Error
        ("time below multi-revolution minimum")); return 0.0;
      elsif R = 0.0 then return Minimum; end if;
      Lo := (if Right then Minimum else Low);
      Hi := (if Right then High else Minimum);
      Bisect (Q, Lo, Hi, Right, True);
      if Lo <= Low then return Hi; elsif Hi >= High then return Lo; end if;
      A := Sample (Q, Lo); B := Sample (Q, Hi);
      return (if abs A < abs B then Lo else Hi);
   end Solve_Multi;
   function Solve (Q : in out Context) return Real is
      type Endpoint is record X, R, W : Real; end record;
      type Ends is array (Boolean) of Endpoint;
      E : Ends; Lo : Real := (if Q.Short then 0.0 else -Limit);
      Hi : constant Real := (if Q.Short then Q.Y0 else Limit
        * (1.0 - O.Epsilon));
      Width, Fraction, X, R : Real; Lower, Previous, Have : Boolean := False;
      Tiny : constant Real := Real'Scaling
        (1.0, (if Real'Digits <= 6 then -126 else -1022));
   begin
      for I in 0 .. 1999 loop
         R := Sample (Q, Lo); exit when R <= 0.0 or else not Q.C.Ok;
         if I = 1999 then Q.C := (False,
           No_Value_Error ("Lambert time bracket limit")); return 0.0;
         end if;
         Lo := Lo * 2.0;
      end loop;
      R := Sample (Q, Lo); E (True) := (Lo, R, R);
      R := Sample (Q, Hi); E (False) := (Hi, R, R);
      for I in 1 .. 300 loop
         Width := E (False).X - E (True).X;
         if Width <= 2.0 * O.Epsilon * O.F_Max (O.F_Max
           (abs E (True).X, abs E (False).X), Tiny) or else not Q.C.Ok
         then return (if abs E (True).R < abs E (False).R then E (True).X
           else E (False).X);
         end if;
         Fraction := -E (True).W / (E (False).W - E (True).W);
         if not (Fraction > 1.0 / 10.0 and Fraction < 9.0 / 10.0) then
            Fraction := 0.5;
         end if;
         X := E (True).X + Fraction * Width; R := Sample (Q, X);
         if R = 0.0 then return X; end if;
         Lower := R < 0.0; E (Lower) := (X, R, R);
         E (not Lower).W := (if Have and then Previous = Lower then
           E (not Lower).W * 0.5 else E (not Lower).R);
         Previous := Lower; Have := True;
      end loop;
      Q.C := (False, No_Convergence_Error ("Lambert time equation"));
      return 0.0;
   end Solve;
   function Velocities
     (R1, R2 : Ty.Vector; Mu : Real; Q : in out Context; Psi : Real)
      return Lambert_Result
   is
      G : constant Real := Q.A * O.Sqrt (Q.Y / Mu);
      C, Radial, Vr1, Vr2, Sin_Theta : Real;
      E1, E2, Normal, V1, V2 : Ty.Vector;
   begin
      if Q.Half_Cos < 0.5 then
         C := (if Psi >= 0.0 then O.Cos (O.Sqrt (Psi) * 0.5)
           else O.Cosh (O.Sqrt (-Psi) * 0.5));
         if Q.Multi and then O.Sin (O.Sqrt (Psi) * 0.5) < 0.0 then C := -C;
         end if;
         Radial := C * O.Sqrt (2.0 * Mu / Q.Y);
         Vr1 := 2.0 * Q.N2 * Q.Half_Cos * Q.Half_Cos / G - Radial;
         Vr2 := Radial - 2.0 * Q.N1 * Q.Half_Cos * Q.Half_Cos / G;
         E1 := V.Scale (1.0 / Q.N1, R1); E2 := V.Scale (1.0 / Q.N2, R2);
         Normal := V.Scale (1.0 / Q.Cr_Norm, Q.Cr);
         Sin_Theta := Q.Cr_Norm / (Q.N1 * Q.N2);
         V1 := V.Add (V.Scale (Vr1, E1), V.Scale (Q.N2 * Sin_Theta / G,
           V.Cross (Normal, E1)));
         V2 := V.Add (V.Scale (Vr2, E2), V.Scale (Q.N1 * Sin_Theta / G,
           V.Cross (Normal, E2)));
      else
         V1 := V.Sub (R2, V.Scale (1.0 - Q.Y / Q.N1, R1));
         V2 := V.Sub (V.Scale (1.0 - Q.Y / Q.N2, R2), R1);
         for I in 1 .. 3 loop V1 (I) := V1 (I) / G; V2 (I) := V2 (I) / G;
         end loop;
      end if;
      for X of V1 loop C := Take (Q.C, Value (X)); end loop;
      for X of V2 loop C := Take (Q.C, Value (X)); end loop;
      return (if Q.C.Ok then (True, (V1, V2)) else (False, Q.C.Err));
   end Velocities;
   function Lambert_Multi
     (R1, R2 : Ty.Vector; Tof, Mu : Real; Direction : Ty.Direction;
      Revs : Revolution_Count; Right_Branch : Boolean) return Lambert_Result
   is
      Q : Context := Endpoints (R1, R2, Tof, Mu, Direction);
      Theta, Tm, Product, Difference, Sin_Quarter, X, R : Real;
   begin
      if not Q.C.Ok then return (False, Q.C.Err); end if;
      Theta := O.Atan2 (Q.Cr_Norm, Q.Product);
      Tm := (if Q.Short then 1.0 else -1.0); Q.Short := False;
      Q.Half_Cos := (if Q.Product < 0.0 then
        O.Sin (O.Atan2 (Q.Cr_Norm, -Q.Product) * 0.5)
        else O.Cos (Theta * 0.5));
      Product := O.Sqrt (Q.N1 * Q.N2);
      Q.A := Take (Q.C, Value (Tm * O.Sqrt (2.0) * Product * Q.Half_Cos));
      Difference := O.Sqrt (Q.N1) - O.Sqrt (Q.N2);
      Sin_Quarter := O.Sin (Theta / 4.0);
      Q.Y0 := (if Tm > 0.0 then Difference * Difference
        + 4.0 * Product * Sin_Quarter * Sin_Quarter
        else Q.N1 + Q.N2 + 2.0 * Product * Q.Half_Cos);
      Q.Radii := Take (Q.C, Value (Q.N1 + Q.N2));
      Q.Sqrt_Mu := O.Sqrt (Mu); Q.Tof := Tof; Q.Multi := Revs /= 0;
      if not Q.Multi and then Q.A > 0.0 then
         R := Sample (Q, 0.0); Q.Short := R > 0.0;
      end if;
      X := (if Q.Multi then Solve_Multi (Q, Revs, Right_Branch)
        else Solve (Q)); R := Sample (Q, X);
      if not Q.C.Ok then return (False, Q.C.Err); end if;
      return Velocities (R1, R2, Mu, Q, Psi_Of (Q, X));
   end Lambert_Multi;
   function Lambert
     (R1, R2 : Ty.Vector; Tof, Mu : Real; Direction : Ty.Direction)
      return Lambert_Result is
     (Lambert_Multi (R1, R2, Tof, Mu, Direction, 0, False));
   function Bounds
     (R1, R2 : Ty.Vector; Mu : Real; D : Ty.Direction) return Context
   is
      Q : Context := Endpoints (R1, R2, 1.0, Mu, D);
      Acute, Half_Cos, Perimeter : Real;
   begin
      if not Q.C.Ok then return Q;
      end if;
      Acute := O.Atan2 (Q.Cr_Norm, abs Q.Product) * 0.5;
      Half_Cos := (if Q.Product < 0.0 then O.Sin (Acute) else O.Cos (Acute));
      Q.Chord := Take (Q.C, Value (V.Norm (V.Sub (R2, R1))));
      Perimeter := Take (Q.C, Value (Q.N1 + Q.N2 + Q.Chord));
      Q.Difference := Take (Q.C, Value
        (2.0 * (Q.N1 / Perimeter) * Half_Cos * Q.N2 * Half_Cos));
      Q.Semiperimeter := Perimeter * 0.5; return Q;
   end Bounds;
   function Lambert_Min_Energy
     (R1, R2 : Ty.Vector; Mu : Real; Direction : Ty.Direction)
      return Minimum_Result
   is
      Q : Context := Bounds (R1, R2, Mu, Direction);
      Axis, Gap, Factor, Time : Real;
   begin
      if not Q.C.Ok then return (False, Q.C.Err); end if;
      Axis := Q.Semiperimeter * 0.5;
      Gap := 2.0 * O.Atan2 (O.Sqrt (Q.Chord), O.Sqrt (Q.Difference));
      Factor := (if Q.Short then Gap + O.Sin (Gap)
        else Real (Tau64) - Gap - O.Sin (Gap));
      Time := Take (Q.C, Value (Axis * O.Sqrt (Axis / Mu) * Factor));
      Axis := Take (Q.C, Value (Axis));
      return (if Q.C.Ok then (True, Axis, Time) else (False, Q.C.Err));
   end Lambert_Min_Energy;
   function Lambert_Parabolic_Time
     (R1, R2 : Ty.Vector; Mu : Real; Direction : Ty.Direction) return Result
   is
      Q : constant Context := Bounds (R1, R2, Mu, Direction);
      Root_S, Root_D, Numerator : Real;
   begin
      if not Q.C.Ok then return Q.C; end if;
      Root_S := O.Sqrt (Q.Semiperimeter); Root_D := O.Sqrt (Q.Difference);
      Numerator := (if Q.Short then Q.Chord * ((Q.Semiperimeter
        + Root_S * Root_D + Q.Difference) / (Root_S + Root_D))
        else Q.Semiperimeter * Root_S + Q.Difference * Root_D);
      return Value (O.Sqrt (2.0) * Numerator / O.Sqrt (Mu) / 3.0);
   end Lambert_Parabolic_Time;
end Ricemath_Orbit.Lambert;
