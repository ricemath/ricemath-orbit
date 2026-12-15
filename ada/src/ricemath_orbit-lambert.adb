with Ada.Numerics;
with Ricemath_Orbit.Float_Ops;
with Ricemath_Orbit.Stumpff;
with Ricemath_Orbit.Vector;
package body Ricemath_Orbit.Lambert with SPARK_Mode => Off is
   package O is new Ricemath_Orbit.Float_Ops (Real);
   package S is new Ricemath_Orbit.Stumpff (Real);
   package V is new Ricemath_Orbit.Vector (Real, Ty);
   use type Ty.Direction;
   use type Revolution_Count;
   Pi64 : constant Long_Float := Ada.Numerics.Pi;
   Pi : constant Real := Real (Pi64);
   Tau64 : constant Long_Float := 2.0 * Ada.Numerics.Pi;
   Tau : constant Real := Real (Tau64);
   Limit : constant Real := 4.0 * Pi * Pi;
   type Check (Ok : Boolean := True) is record
      case Ok is
         when True  => null;
         when False => Err : Ricemath_Orbit.Error;
      end case;
   end record;
   function Value (X : Real) return Result is
     (if O.Is_Finite (X) then (Ok => True, Value => X)
      else (Ok => False, Err => No_Value_Error
        ("the result is not a finite value of the type")));
   function Inputs (R1, R2 : Ty.Vector; Tof, Mu : Real) return Check is
      type Vectors is array (1 .. 2) of Ty.Vector;
      type Scalars is array (1 .. 2) of Real;
   begin
      for I in 1 .. 2 loop
         declare
            A : constant Ty.Vector := Vectors'[R1, R2] (I);
         begin
            if (for some X of A => not O.Is_Finite (X))
              or else (for all X of A => X = 0.0)
            then
               return (Ok => False, Err => Invalid_Input_Error
                 ((if I = 1 then "r1" else "r2"),
                  "must have finite parts and be nonzero"));
            end if;
         end;
      end loop;
      for I in 1 .. 2 loop
         declare
            X : constant Real := Scalars'[Tof, Mu] (I);
         begin
            if not O.Is_Finite (X) or else X <= 0.0 then
               return (Ok => False, Err => Invalid_Input_Error
                 ((if I = 1 then "tof" else "mu"),
                  "must be finite and greater than 0"));
            end if;
         end;
      end loop;
      return (Ok => True);
   end Inputs;
   type Geometry is record
      N1, N2, Cr_Norm, Product, Half_Cos, A, Y0 : Real := 0.0;
      Cr : Ty.Vector := [others => 0.0];
      Short : Boolean := False;
   end record;
   procedure Endpoints
     (R1, R2 : Ty.Vector; Direction : Ty.Direction;
      G : out Geometry; C : out Check)
   is
      X : Result;
   begin
      G := (others => <>);
      X := Value (V.Norm (R1));
      if not X.Ok then C := (False, X.Err); return; end if;
      G.N1 := X.Value;
      X := Value (V.Norm (R2));
      if not X.Ok then C := (False, X.Err); return; end if;
      G.N2 := X.Value; G.Cr := V.Cross (R1, R2);
      X := Value (V.Norm (G.Cr));
      if not X.Ok then C := (False, X.Err); return; end if;
      G.Cr_Norm := X.Value;
      if G.Cr_Norm = 0.0 then
         C := (False, No_Value_Error
           ("collinear positions do not fix a transfer plane")); return;
      end if;
      X := Value (V.Dot (R1, R2));
      if not X.Ok then C := (False, X.Err); return; end if;
      G.Product := X.Value;
      G.Short := (G.Cr (3) >= 0.0) = (Direction = Ty.Prograde);
      C := (Ok => True);
   end Endpoints;
   type Equation is record
      Radii, A, Sqrt_Mu, Tof, Y0 : Real;
      Short, Multi : Boolean := False;
   end record;
   type Sample_Result (Ok : Boolean := True) is record
      case Ok is
         when True => Y, Residual : Real;
         when False => Err : Ricemath_Orbit.Error;
      end case;
   end record;
   function Psi_Of (Q : Equation; Coordinate : Real) return Real is
      H : Real;
   begin
      if not Q.Short then return Coordinate; end if;
      H := O.Asinh (O.Sqrt (O.F_Max (Q.Y0 - Coordinate, 0.0)
        / (2.0 * O.Sqrt (2.0) * Q.A)));
      return -16.0 * H * H;
   end Psi_Of;
   function Sample (Q : Equation; Coordinate : Real) return Sample_Result is
      Psi : constant Real := Psi_Of (Q, Coordinate);
      C2 : constant S.Result := S.Stumpff_C2 (Psi);
      C3 : S.Result;
      B : constant Real := O.Sqrt (2.0) * Q.A;
      Y, Chi, Time, H, Hcos, Root, Numerator : Real;
      X : Result;
   begin
      if not C2.Ok then return (False, C2.Err); end if;
      C3 := S.Stumpff_C3 (Psi);
      if not C3.Ok then return (False, C3.Err); end if;
      if Q.Multi then
         Y := Q.Radii + Q.A * (Psi * C3.Value - 1.0) / O.Sqrt (C2.Value);
      elsif Q.Short then Y := Coordinate;
      else
         declare C : constant S.Result := S.Stumpff_C2 (Psi / 4.0); begin
            if not C.Ok then return (False, C.Err); end if;
            Y := Q.Y0 + B * Psi * C.Value / 4.0;
         end;
      end if;
      X := Value (Y);
      if not X.Ok then return (False, X.Err); end if;
      if Y < 0.0 and then not Q.Multi then return (True, Y, -Q.Tof); end if;
      Chi := O.Sqrt (Y / C2.Value);
      if not Q.Multi and then Psi < -1.0 and then Q.A < 0.0 then
         Root := O.Sqrt (-Psi); H := O.Sinh (Root * 0.5);
         Hcos := O.Cosh (Root * 0.5);
         Numerator := Q.Radii * (2.0 * H * Hcos - Root)
           + B * (Root * Hcos - 2.0 * H);
         Time := O.Sqrt (Y) * Numerator / (2.0 * O.Sqrt (2.0) * H * H * H);
      else Time := Chi * Chi * Chi * C3.Value + Q.A * O.Sqrt (Y);
      end if;
      X := Value (Time / Q.Sqrt_Mu - Q.Tof);
      return (if X.Ok then (True, Y, X.Value) else (False, X.Err));
   end Sample;
   function Slope (Q : Equation; Psi : Real) return Result is
      C2 : constant S.Result := S.Stumpff_C2 (Psi);
      C3 : S.Result;
      Z : Sample_Result;
      D2, D3, Dy, Chi : Real;
   begin
      if not C2.Ok then return (False, C2.Err); end if;
      C3 := S.Stumpff_C3 (Psi);
      if not C3.Ok then return (False, C3.Err); end if;
      Z := Sample (Q, Psi);
      if not Z.Ok then return (False, Z.Err); end if;
      D2 := (1.0 - Psi * C3.Value - 2.0 * C2.Value) / (2.0 * Psi);
      D3 := (C2.Value - 3.0 * C3.Value) / (2.0 * Psi);
      Dy := Q.A * O.Sqrt (C2.Value) / 4.0;
      Chi := O.Sqrt (Z.Y / C2.Value);
      return Value (Chi * Chi * Chi * (D3 + 3.0 * 0.5 * C3.Value
        * (Dy / Z.Y - D2 / C2.Value)) + Q.A * Dy / (2.0 * O.Sqrt (Z.Y)));
   end Slope;
   function Solve_Multi
     (Q : Equation; Revs : Revolution_Count; Right : Boolean) return Result
   is
      N : constant Real := Real (Interfaces.Shift_Right (Revs, 16))
        * (Real (65_535) + 1.0) + Real (Revs and 65_535);
      Low : constant Real := Limit * N * N;
      High : constant Real := Limit * (N + 1.0) * (N + 1.0);
      Lo : Real := Low; Hi : Real := High; Mid, Minimum : Real;
      X : Result; Z, Lower, Upper : Sample_Result;
   begin
      if High - Low <= 16.0 * O.Epsilon * High then
         return (False, No_Value_Error
           ("revolution interval is not representable"));
      end if;
      for I in 1 .. 300 loop
         Mid := Lo + (Hi - Lo) * 0.5;
         exit when Mid <= Lo or else Mid >= Hi;
         X := Slope (Q, Mid);
         if not X.Ok then return X; end if;
         if X.Value < 0.0 then Lo := Mid; else Hi := Mid; end if;
      end loop;
      Minimum := Lo + (Hi - Lo) * 0.5; Z := Sample (Q, Minimum);
      if not Z.Ok then return (False, Z.Err); end if;
      if Z.Residual > 0.0 then
         return (False, No_Value_Error
           ("time below multi-revolution minimum"));
      elsif Z.Residual = 0.0 then return (True, Minimum);
      end if;
      Lo := (if Right then Minimum else Low);
      Hi := (if Right then High else Minimum);
      for I in 1 .. 300 loop
         Mid := Lo + (Hi - Lo) * 0.5;
         if Mid <= Lo or else Mid >= Hi then
            if Lo <= Low then return (True, Hi); end if;
            if Hi >= High then return (True, Lo); end if;
            Lower := Sample (Q, Lo);
            if not Lower.Ok then return (False, Lower.Err); end if;
            Upper := Sample (Q, Hi);
            if not Upper.Ok then return (False, Upper.Err); end if;
            return (True, (if abs Lower.Residual < abs Upper.Residual then Lo
              else Hi));
         end if;
         Z := Sample (Q, Mid);
         if not Z.Ok then return (False, Z.Err); end if;
         if Z.Residual = 0.0 then return (True, Mid); end if;
         if (Z.Residual < 0.0) = Right then Lo := Mid; else Hi := Mid; end if;
      end loop;
      return (False, No_Convergence_Error
        ("multi-revolution Lambert time equation"));
   end Solve_Multi;
   function Solve (Q : Equation) return Result is
      type Endpoint is record
         Coordinate, Residual, Weight : Real;
      end record;
      Lo : Real := (if Q.Short then 0.0 else -Limit);
      Hi : constant Real := (if Q.Short then Q.Y0 else Limit * (1.0 -
        O.Epsilon));
      Lower, Upper : Endpoint; Z : Sample_Result;
      Width, Magnitude, Fraction, Coordinate : Real;
      Previous, Have_Previous, Is_Lower : Boolean := False;
      Tiny : constant Real := Real'Scaling (1.0, (if Real'Digits <= 6 then
        -126 else -1022));
   begin
      for I in 0 .. 1999 loop
         Z := Sample (Q, Lo);
         if not Z.Ok then return (False, Z.Err); end if;
         exit when Z.Residual <= 0.0;
         if I = 1999 then return (False, No_Value_Error
           ("Lambert time bracket limit"));
         end if;
         Lo := Lo * 2.0;
      end loop;
      Z := Sample (Q, Lo);
      if not Z.Ok then return (False, Z.Err); end if;
      Lower := (Lo, Z.Residual, Z.Residual); Z := Sample (Q, Hi);
      if not Z.Ok then return (False, Z.Err); end if;
      Upper := (Hi, Z.Residual, Z.Residual);
      for I in 1 .. 300 loop
         Width := Upper.Coordinate - Lower.Coordinate;
         Magnitude := O.F_Max (O.F_Max (abs Lower.Coordinate, abs
           Upper.Coordinate), Tiny);
         if Width <= 2.0 * O.Epsilon * Magnitude then
            return (True, (if abs Lower.Residual < abs Upper.Residual
              then Lower.Coordinate else Upper.Coordinate));
         end if;
         Fraction := -Lower.Weight / (Upper.Weight - Lower.Weight);
         if not (Fraction > 1.0 / 10.0 and Fraction < 9.0 / 10.0) then
            Fraction := 0.5;
         end if;
         Coordinate := Lower.Coordinate + Fraction * Width;
         Z := Sample (Q, Coordinate);
         if not Z.Ok then return (False, Z.Err); end if;
         if Z.Residual = 0.0 then return (True, Coordinate); end if;
         Is_Lower := Z.Residual < 0.0;
         if Is_Lower then
            Lower := (Coordinate, Z.Residual, Z.Residual);
            Upper.Weight := (if Have_Previous and then Previous = Is_Lower
              then Upper.Weight * 0.5 else Upper.Residual);
         else
            Upper := (Coordinate, Z.Residual, Z.Residual);
            Lower.Weight := (if Have_Previous and then Previous = Is_Lower
              then Lower.Weight * 0.5 else Lower.Residual);
         end if;
         Previous := Is_Lower; Have_Previous := True;
      end loop;
      return (False, No_Convergence_Error ("Lambert time equation"));
   end Solve;
   function Velocities
     (R1, R2 : Ty.Vector; Mu : Real; B : Geometry; Psi, Y : Real;
      Multi : Boolean) return Lambert_Result
   is
      G : constant Real := B.A * O.Sqrt (Y / Mu);
      C, Radial, Vr1, Vr2, Sin_Theta : Real;
      E1, E2, Normal, V1, V2 : Ty.Vector;
   begin
      if B.Half_Cos < 0.5 then
         C := (if Psi >= 0.0 then O.Cos (O.Sqrt (Psi) * 0.5)
               else O.Cosh (O.Sqrt (-Psi) * 0.5));
         if Multi and then O.Sin (O.Sqrt (Psi) * 0.5) < 0.0 then C := -C; end
           if;
         Radial := C * O.Sqrt (2.0 * Mu / Y);
         Vr1 := 2.0 * B.N2 * B.Half_Cos * B.Half_Cos / G - Radial;
         Vr2 := Radial - 2.0 * B.N1 * B.Half_Cos * B.Half_Cos / G;
         E1 := V.Scale (1.0 / B.N1, R1); E2 := V.Scale (1.0 / B.N2, R2);
         Normal := V.Scale (1.0 / B.Cr_Norm, B.Cr);
         Sin_Theta := B.Cr_Norm / (B.N1 * B.N2);
         V1 := V.Add (V.Scale (Vr1, E1), V.Scale (B.N2 * Sin_Theta / G,
           V.Cross (Normal, E1)));
         V2 := V.Add (V.Scale (Vr2, E2), V.Scale (B.N1 * Sin_Theta / G,
           V.Cross (Normal, E2)));
      else
         V1 := V.Sub (R2, V.Scale (1.0 - Y / B.N1, R1));
         V2 := V.Sub (V.Scale (1.0 - Y / B.N2, R2), R1);
         for I in 1 .. 3 loop V1 (I) := V1 (I) / G; V2 (I) := V2 (I) / G; end
           loop;
      end if;
      if (for some X of V1 => not O.Is_Finite (X))
        or else (for some X of V2 => not O.Is_Finite (X))
      then return (False, No_Value_Error
        ("the result is not a finite value of the type"));
      end if;
      return (True, (V1, V2));
   end Velocities;
   function Lambert_Multi
     (R1, R2 : Ty.Vector; Tof, Mu : Real; Direction : Ty.Direction;
      Revs : Revolution_Count; Right_Branch : Boolean) return Lambert_Result
   is
      C : Check := Inputs (R1, R2, Tof, Mu);
      B : Geometry; Theta, Tm, Root_Product, Difference, Quarter_Sin : Real;
      Q : Equation; X : Result; Z : Sample_Result;
   begin
      if not C.Ok then return (False, C.Err); end if;
      Endpoints (R1, R2, Direction, B, C);
      if not C.Ok then return (False, C.Err); end if;
      Theta := O.Atan2 (B.Cr_Norm, B.Product); Tm := (if B.Short then 1.0
        else -1.0);
      B.Half_Cos := (if B.Product < 0.0 then O.Sin (O.Atan2 (B.Cr_Norm,
        -B.Product) * 0.5)
                    else O.Cos (Theta * 0.5));
      Root_Product := O.Sqrt (B.N1 * B.N2);
      X := Value (Tm * O.Sqrt (2.0) * Root_Product * B.Half_Cos);
      if not X.Ok then return (False, X.Err); end if;
      B.A := X.Value; Difference := O.Sqrt (B.N1) - O.Sqrt (B.N2);
      Quarter_Sin := O.Sin (Theta / 4.0);
      B.Y0 := (if Tm > 0.0 then Difference * Difference
        + 4.0 * Root_Product * Quarter_Sin * Quarter_Sin
        else B.N1 + B.N2 + 2.0 * Root_Product * B.Half_Cos);
      X := Value (B.N1 + B.N2);
      if not X.Ok then return (False, X.Err); end if;
      Q := (X.Value, B.A, O.Sqrt (Mu), Tof, B.Y0, False, Revs /= 0);
      if Revs /= 0 then X := Solve_Multi (Q, Revs, Right_Branch);
      else
         if B.A > 0.0 then
            Z := Sample (Q, 0.0);
            if not Z.Ok then return (False, Z.Err); end if;
            Q.Short := Z.Residual > 0.0;
         end if;
         X := Solve (Q);
      end if;
      if not X.Ok then return (False, X.Err); end if;
      Z := Sample (Q, X.Value);
      if not Z.Ok then return (False, Z.Err); end if;
      return Velocities (R1, R2, Mu, B, Psi_Of (Q, X.Value), Z.Y, Revs /= 0);
   end Lambert_Multi;
   function Lambert
     (R1, R2 : Ty.Vector; Tof, Mu : Real; Direction : Ty.Direction)
      return Lambert_Result is
     (Lambert_Multi (R1, R2, Tof, Mu, Direction, 0, False));
   procedure Bounds
     (R1, R2 : Ty.Vector; Mu : Real; Direction : Ty.Direction;
      Semiperimeter, Difference, Chord : out Real; Short : out Boolean;
      C : out Check)
   is
      G : Geometry; Acute, Half_Cos, Perimeter : Real; X : Result;
   begin
      Semiperimeter := 0.0; Difference := 0.0; Chord := 0.0; Short := False;
      C := Inputs (R1, R2, 1.0, Mu);
      if not C.Ok then return; end if;
      Endpoints (R1, R2, Direction, G, C);
      if not C.Ok then return; end if;
      Short := G.Short; Acute := O.Atan2 (G.Cr_Norm, abs G.Product) * 0.5;
      Half_Cos := (if G.Product < 0.0 then O.Sin (Acute) else O.Cos (Acute));
      X := Value (V.Norm (V.Sub (R2, R1)));
      if not X.Ok then C := (False, X.Err); return; end if;
      Chord := X.Value; X := Value (G.N1 + G.N2 + Chord);
      if not X.Ok then C := (False, X.Err); return; end if;
      Perimeter := X.Value;
      X := Value (2.0 * (G.N1 / Perimeter) * Half_Cos * G.N2 * Half_Cos);
      if not X.Ok then C := (False, X.Err); return; end if;
      Difference := X.Value; Semiperimeter := Perimeter * 0.5;
   end Bounds;
   function Lambert_Min_Energy
     (R1, R2 : Ty.Vector; Mu : Real; Direction : Ty.Direction)
      return Minimum_Result
   is
      Semiperimeter, Difference, Chord, Axis, Angle_Gap, Factor : Real;
      Short : Boolean; C : Check; X, Time : Result;
   begin
      Bounds (R1, R2, Mu, Direction, Semiperimeter, Difference, Chord, Short,
        C);
      if not C.Ok then return (False, C.Err); end if;
      Axis := Semiperimeter * 0.5;
      Angle_Gap := 2.0 * O.Atan2 (O.Sqrt (Chord), O.Sqrt (Difference));
      Factor := (if Short then Angle_Gap + O.Sin (Angle_Gap) else Tau -
        Angle_Gap - O.Sin (Angle_Gap));
      Time := Value (Axis * O.Sqrt (Axis / Mu) * Factor); X := Value (Axis);
      if not X.Ok then return (False, X.Err); end if;
      return (if Time.Ok then (True, X.Value, Time.Value) else (False,
        Time.Err));
   end Lambert_Min_Energy;
   function Lambert_Parabolic_Time
     (R1, R2 : Ty.Vector; Mu : Real; Direction : Ty.Direction) return Result
   is
      Semiperimeter, Difference, Chord, Root_S, Root_D, Numerator : Real;
      Short : Boolean; C : Check;
   begin
      Bounds (R1, R2, Mu, Direction, Semiperimeter, Difference, Chord, Short,
        C);
      if not C.Ok then return (False, C.Err); end if;
      Root_S := O.Sqrt (Semiperimeter); Root_D := O.Sqrt (Difference);
      Numerator := (if Short then Chord * ((Semiperimeter + Root_S * Root_D
        + Difference) / (Root_S + Root_D)) else Semiperimeter * Root_S +
          Difference * Root_D);
      return Value (O.Sqrt (2.0) * Numerator / O.Sqrt (Mu) / 3.0);
   end Lambert_Parabolic_Time;
end Ricemath_Orbit.Lambert;
