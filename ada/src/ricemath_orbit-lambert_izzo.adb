with Ada.Numerics, Ricemath_Orbit.Float_Ops, Ricemath_Orbit.Vector;
package body Ricemath_Orbit.Lambert_Izzo with SPARK_Mode => Off is
   package O is new Ricemath_Orbit.Float_Ops (Real);
   package V is new Ricemath_Orbit.Vector (Real, Ty); subtype Vec is Ty.Vector;
   use type Ty.Direction; use type Revolution_Count;
   Tau : constant Real := Real (Long_Float'(2.0 * Ada.Numerics.Pi));

   --  Dimensionless time of flight for x; Real'Last outside the domain.
   function Time_Of_X (X, Lambda : Real; Revs : Natural) return Real is
      L2 : constant Real := Lambda * Lambda;
      D : constant Real := 1.0 - X * X;
      A, Alpha, Beta : Real;
   begin
      if X <= -1.0 or else (Revs > 0 and then X >= 1.0) then
         return Real'Last;
      end if;
      if X = 1.0 then return 2.0 / 3.0 * (1.0 - L2 * Lambda); end if;
      if X < 1.0 then
         A := 1.0 / D;
         Alpha := 2.0 * O.Acos (X);
         Beta := O.Copysign (2.0, Lambda) * O.Asin (O.Sqrt (L2 * D));
         return A * O.Sqrt (A) * 0.5
           * (Alpha - O.Sin (Alpha) - Beta + O.Sin (Beta) + Tau * Real (Revs));
      end if;
      A := 1.0 / (-D);
      Alpha := 2.0 * O.Ln (X + O.Sqrt (X * X - 1.0));
      Beta := O.Copysign (2.0, Lambda) * O.Asinh (O.Sqrt (L2 * (-D)));
      return A * O.Sqrt (A) * 0.5
        * (O.Sinh (Alpha) - Alpha - O.Sinh (Beta) + Beta);
   end Time_Of_X;

   --  Bisection of Time_Of_X (x) - Target; Decreasing gives the slope sign.
   function Bisect
     (Low, High, Target, Lambda : Real; Revs : Natural; Decreasing : Boolean)
      return Real
   is
      Lo : Real := Low; Hi : Real := High; Mid : Real;
   begin
      for I in 1 .. 4000 loop
         Mid := Lo + (Hi - Lo) * 0.5;
         exit when Mid <= Lo or else Mid >= Hi;
         if (Time_Of_X (Mid, Lambda, Revs) > Target) = Decreasing then
            Lo := Mid;
         else
            Hi := Mid;
         end if;
      end loop;
      return Lo + (Hi - Lo) * 0.5;
   end Bisect;

   procedure Solve_X
     (Lambda, T : Real; Revs : Natural; Right : Boolean;
      X : out Real; Found : out Boolean)
   is
      Hi : Real := 2.0;
      G, A, B, C, D, Xm : Real;
   begin
      Found := True; X := 0.0;
      if Revs = 0 then
         for I in 1 .. 2000 loop
            exit when Time_Of_X (Hi, Lambda, 0) < T;
            Hi := Hi * 2.0;
         end loop;
         X := Bisect (-1.0, Hi, T, Lambda, 0, True);
         return;
      end if;
      --  Golden-section search for the time minimum on (-1, 1).
      G := (3.0 - O.Sqrt (5.0)) * 0.5; A := -1.0; B := 1.0;
      for I in 1 .. 400 loop
         C := A + G * (B - A); D := B - G * (B - A);
         exit when not (C > A and then D < B and then C < D);
         if Time_Of_X (C, Lambda, Revs) < Time_Of_X (D, Lambda, Revs) then
            B := D;
         else
            A := C;
         end if;
      end loop;
      Xm := (A + B) * 0.5;
      if Time_Of_X (Xm, Lambda, Revs) > T then Found := False; return; end if;
      X := (if Right then Bisect (Xm, 1.0, T, Lambda, Revs, False)
            else Bisect (-1.0, Xm, T, Lambda, Revs, True));
   end Solve_X;

   function No_Value (Reason : String) return Lambert_Result is
     (False, No_Value_Error (Reason));

   function Bad (Name, Reason : String) return Lambert_Result is
     (False, Invalid_Input_Error (Name, Reason));

   function Izzo
     (R1, R2 : Vec; Tof, Mu : Real; Direction : Ty.Direction;
      Revs : Natural; Right : Boolean) return Lambert_Result
   is
      function Usable (R : Vec) return Boolean is
        ((for all P of R => O.Is_Finite (P))
         and then not (for all P of R => P = 0.0));
      function Positive_Finite (P : Real) return Boolean is
        (O.Is_Finite (P) and then P > 0.0);
      N1, N2, Chord, Hn, S, Lambda, T, X, Gamma, Rho, Sigma, Y, Ly,
        Vr1, Vr2, Vt : Real;
      H, Ih, Ir1, Ir2, It1, It2, V1, V2 : Vec;
      Found : Boolean;
   begin
      if not Usable (R1) then
         return Bad ("r1", "must have finite parts and be nonzero");
      elsif not Usable (R2) then
         return Bad ("r2", "must have finite parts and be nonzero");
      elsif not Positive_Finite (Tof) then
         return Bad ("tof", "must be finite and greater than 0");
      elsif not Positive_Finite (Mu) then
         return Bad ("mu", "must be finite and greater than 0");
      end if;
      N1 := V.Norm (R1); N2 := V.Norm (R2); Chord := V.Norm (V.Sub (R2, R1));
      H := V.Cross (R1, R2); Hn := V.Norm (H);
      if not (O.Is_Finite (N1) and then O.Is_Finite (N2)
              and then O.Is_Finite (Chord) and then O.Is_Finite (Hn))
        or else Hn = 0.0
      then
         return No_Value ("collinear positions do not fix a transfer plane");
      end if;
      S := (N1 + N2 + Chord) * 0.5;
      Lambda := O.Sqrt (O.F_Max (1.0 - Chord / S, 0.0));
      Ih := V.Scale (1.0 / Hn, H);
      Ir1 := V.Scale (1.0 / N1, R1); Ir2 := V.Scale (1.0 / N2, R2);
      It1 := V.Cross (Ih, Ir1); It2 := V.Cross (Ih, Ir2);
      if (H (3) >= 0.0) /= (Direction = Ty.Prograde) then
         Lambda := -Lambda;
         It1 := V.Scale (-1.0, It1); It2 := V.Scale (-1.0, It2);
      end if;
      T := O.Sqrt (2.0 * Mu / (S * S * S)) * Tof;
      Solve_X (Lambda, T, Revs, Right, X, Found);
      if not Found then
         return No_Value ("time below multi-revolution minimum");
      elsif not O.Is_Finite (X) then
         return No_Value ("Izzo root is not finite");
      end if;
      Gamma := O.Sqrt (Mu * S * 0.5);
      Rho := (N1 - N2) / Chord;
      Sigma := O.Sqrt (O.F_Max (1.0 - Rho * Rho, 0.0));
      Y := O.Sqrt (1.0 - Lambda * Lambda * (1.0 - X * X));
      Ly := Lambda * Y;
      Vr1 := Gamma * ((Ly - X) - Rho * (Ly + X)) / N1;
      Vr2 := -Gamma * ((Ly - X) + Rho * (Ly + X)) / N2;
      Vt := Gamma * Sigma * (Y + Lambda * X);
      V1 := V.Add (V.Scale (Vr1, Ir1), V.Scale (Vt / N1, It1));
      V2 := V.Add (V.Scale (Vr2, Ir2), V.Scale (Vt / N2, It2));
      if not (for all P of V1 => O.Is_Finite (P))
        or else not (for all P of V2 => O.Is_Finite (P))
      then
         return No_Value ("Izzo velocities are not finite");
      end if;
      return (True, (V1, V2));
   end Izzo;

   function Lambert_Izzo
     (R1, R2 : Vec; Tof, Mu : Real; Direction : Ty.Direction)
      return Lambert_Result is
     (Izzo (R1, R2, Tof, Mu, Direction, 0, False));

   function Lambert_Izzo_Multi
     (R1, R2 : Vec; Tof, Mu : Real; Direction : Ty.Direction;
      Revs : Revolution_Count; Right_Branch : Boolean) return Lambert_Result is
   begin
      if Revs > 65_535 then
         return Bad ("revs", "must be at most 65535");
      end if;
      return Izzo (R1, R2, Tof, Mu, Direction, Natural (Revs), Right_Branch);
   end Lambert_Izzo_Multi;
end Ricemath_Orbit.Lambert_Izzo;
