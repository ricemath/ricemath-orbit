with Ada.Numerics;
with Ada.Numerics.Long_Elementary_Functions;
use Ada.Numerics.Long_Elementary_Functions;

package body Ricemath_Orbit.Sgp4 with SPARK_Mode => Off is
   Pi  : constant Long_Float := Long_Float (Ada.Numerics.Pi);
   Tau : constant Long_Float := 2.0 * Pi;

   function Is_Finite (X : Long_Float) return Boolean is
     (X = X and then abs X <= Long_Float'Last);

   --  C fmod: the sign follows the dividend.
   function Fmod (X, Y : Long_Float) return Long_Float is
     (X - Y * Long_Float'Truncation (X / Y));

   function Display (K : Sgp4_Kind) return String is
   begin
      case K is
         when Eccentricity_Out_Of_Range => return
            "SGP4 eccentricity out of range";
         when Negative_Mean_Motion =>
            return "SGP4 mean motion must be positive and finite";
         when Decayed_Satellite => return "SGP4 satellite has decayed";
         when Deep_Space_Not_Supported =>
            return "SGP4 deep-space orbits (period >= 225 minutes)"
              & " are not supported";
         when Invalid_Input_Value => return
            "SGP4 input must be finite and within range";
         when No_Convergence_Kind => return
            "SGP4 Kepler equation did not converge";
      end case;
   end Display;

   function Sgp4_Init
     (Tle : Ricemath_Orbit.Tle.Element_Set;
      Constants : Gravity_Constants := Wgs72) return Init_Result
   is
      M : Model;
   begin
      if not Is_Finite (Tle.Eccentricity) or else Tle.Eccentricity < 0.0
        or else Tle.Eccentricity >= 1.0
      then
         return (Ok => False, Err => Eccentricity_Out_Of_Range);
      end if;
      if not Is_Finite (Tle.Mean_Motion) or else Tle.Mean_Motion <= 0.0 then
         return (Ok => False, Err => Negative_Mean_Motion);
      end if;
      if not Is_Finite (Tle.Bstar) or else not Is_Finite (Tle.Inclination)
        or else Tle.Inclination < 0.0 or else Tle.Inclination > 180.0
        or else not Is_Finite (Tle.Raan) or else not Is_Finite
           (Tle.Arg_Perigee)
        or else not Is_Finite (Tle.Mean_Anomaly)
      then
         return (Ok => False, Err => Invalid_Input_Value);
      end if;
      declare
         Mu : Long_Float;
      begin
         if Constants = Wgs72 then
            M.Radius := 6378.135; Mu := 398600.8; M.J2 := 0.001082616;
            M.J3 := -0.00000253881; M.J4 := -0.00000165597;
         else
            M.Radius := 6378.137; Mu := 398600.4418; M.J2 := 0.00108262998905;
            M.J3 := -0.00000253215306; M.J4 := -0.00000161098761;
         end if;
         M.Xke := 60.0 / Sqrt (M.Radius * M.Radius * M.Radius / Mu);
      end;
      declare
         Deg   : constant Long_Float := Pi / 180.0;
         I     : constant Long_Float := Tle.Inclination * Deg;
         E     : constant Long_Float := Tle.Eccentricity;
         N0    : constant Long_Float := Tle.Mean_Motion * (Tau / 1440.0);
         A1    : constant Long_Float := (M.Xke / N0) ** (2.0 / 3.0);
         Beta2 : constant Long_Float := 1.0 - E * E;
         C     : constant Long_Float := Cos (I);
         Corr  : constant Long_Float :=
           0.75 * M.J2 * (3.0 * C * C - 1.0) / (Beta2 * Sqrt (Beta2));
         D1    : constant Long_Float := Corr / (A1 * A1);
         A0    : constant Long_Float :=
           A1 * (1.0 - D1 * (1.0 / 3.0 + D1 * (1.0 + 134.0 * D1 / 81.0)));
         N     : constant Long_Float := N0 / (1.0 + Corr / (A0 * A0));
      begin
         if not Is_Finite (N) or else N <= 0.0 then
            return (Ok => False, Err => Negative_Mean_Motion);
         end if;
         if Tau / N >= 225.0 then
            return (Ok => False, Err => Deep_Space_Not_Supported);
         end if;
         M.A := (M.Xke / N) ** (2.0 / 3.0);
         M.N := N; M.E := E; M.I := I;
         M.Node := Tle.Raan * Deg; M.Arg := Tle.Arg_Perigee * Deg;
         M.Mean := Tle.Mean_Anomaly * Deg; M.Bstar := Tle.Bstar;
      end;
      --  Drag terms.
      declare
         Perigee : constant Long_Float := (M.A * (1.0 - M.E) - 1.0) * M.Radius;
         S_Height : constant Long_Float :=
           (if Perigee < 156.0 then Long_Float'Max (Perigee - 78.0, 20.0) else
              78.0);
         S : constant Long_Float := 1.0 + S_Height / M.Radius;
         Q : constant Long_Float := ((120.0 - S_Height) / M.Radius) ** 4;
         Xi : constant Long_Float := 1.0 / (M.A - S);
         Eta : constant Long_Float := M.A * M.E * Xi;
         Eta2 : constant Long_Float := Eta * Eta;
         Ecc_Eta : constant Long_Float := M.E * Eta;
         Psi2 : constant Long_Float := abs (1.0 - Eta2);
         Coef : constant Long_Float := Q * Xi ** 4 / Psi2 ** 3.5;
         C : constant Long_Float := Cos (M.I);
         Theta2 : constant Long_Float := C * C;
         Beta2 : constant Long_Float := 1.0 - M.E * M.E;
         C2 : constant Long_Float :=
           Coef * M.N * (M.A * (1.0 + 1.5 * Eta2 + Ecc_Eta * (4.0 + Eta2))
             + 0.375 * M.J2 * Xi / Psi2 * (3.0 * Theta2 - 1.0)
               * (8.0 + 3.0 * Eta2 * (8.0 + Eta2)));
         C1 : constant Long_Float := M.Bstar * C2;
         C3 : constant Long_Float :=
           (if M.E > 1.0E-4
            then -2.0 * Q * Xi ** 5 * M.J3 / M.J2 * M.N * Sin (M.I) / M.E
            else 0.0);
         C4 : constant Long_Float :=
           2.0 * M.N * Coef * M.A * Beta2
           * (Eta * (2.0 + 0.5 * Eta2) + M.E * (0.5 + 2.0 * Eta2)
              - M.J2 * Xi / (M.A * Psi2)
                * (-3.0 * (3.0 * Theta2 - 1.0)
                   * (1.0 + 1.5 * Eta2 - Ecc_Eta * (2.0 + 0.5 * Eta2))
                   + 0.75 * (1.0 - Theta2)
                     * (2.0 * Eta2 - Ecc_Eta * (1.0 + Eta2))
                     * Cos (2.0 * M.Arg)));
         D2 : constant Long_Float := 4.0 * M.A * Xi * C1 * C1;
         D3 : constant Long_Float :=
           4.0 / 3.0 * M.A * Xi * Xi * (17.0 * M.A + S) * C1 * C1 * C1;
         D4 : constant Long_Float :=
           2.0 / 3.0 * M.A * M.A * Xi ** 3 * (221.0 * M.A + 31.0 * S) * C1
              ** 4;
      begin
         M.C1 := C1; M.C4 := C4;
         M.C5 := 2.0 * Coef * M.A * Beta2
           * (1.0 + 2.75 * (Eta2 + Ecc_Eta) + Ecc_Eta * Eta2);
         M.Eta := Eta; M.D2 := D2; M.D3 := D3; M.D4 := D4;
         M.Simple := Perigee < 220.0;
         M.D_Arg := M.Bstar * C3 * Cos (M.Arg);
         M.D_Mean := (if M.E > 1.0E-4
                      then -2.0 / 3.0 * Q * Xi ** 4 * M.Bstar / Ecc_Eta else
                         0.0);
         M.T3 := D2 + 2.0 * C1 * C1;
         M.T4 := (3.0 * D3 + 12.0 * C1 * D2 + 10.0 * C1 * C1 * C1) / 4.0;
         M.T5 := (3.0 * D4 + 12.0 * C1 * D3 + 6.0 * D2 * D2
                  + 30.0 * C1 * C1 * D2 + 15.0 * C1 ** 4) / 5.0;
      end;
      --  Secular rates.
      declare
         C : constant Long_Float := Cos (M.I);
         C2 : constant Long_Float := C * C;
         C4 : constant Long_Float := C2 * C2;
         Beta2 : constant Long_Float := 1.0 - M.E * M.E;
         Invp2 : constant Long_Float := 1.0 / (M.A * M.A * Beta2 * Beta2);
         T1 : constant Long_Float := 1.5 * M.J2 * Invp2 * M.N;
         T2 : constant Long_Float := 0.5 * T1 * M.J2 * Invp2;
         T3 : constant Long_Float := -0.46875 * M.J4 * Invp2 * Invp2 * M.N;
         Sb : constant Long_Float := Sqrt (Beta2);
      begin
         M.R_Mean := M.N + 0.5 * T1 * Sb * (3.0 * C2 - 1.0)
           + 0.0625 * T2 * Sb * (13.0 - 78.0 * C2 + 137.0 * C4);
         M.R_Arg := -0.5 * T1 * (1.0 - 5.0 * C2)
           + 0.0625 * T2 * (7.0 - 114.0 * C2 + 395.0 * C4)
           + T3 * (3.0 - 36.0 * C2 + 49.0 * C4);
         M.R_Node := -T1 * C
           + (0.5 * T2 * (4.0 - 19.0 * C2) + 2.0 * T3 * (3.0 - 7.0 * C2)) * C;
         M.R_Node_Drag := -3.5 * Beta2 * T1 * C * M.C1;
      end;
      return (Ok => True, Value => M);
   end Sgp4_Init;

   function Sgp4_Propagate (M : Model; Minutes : Long_Float) return
      State_Result is
      T : constant Long_Float := Minutes;
      A, E, Mean, Arg, Node, N : Long_Float;
   begin
      if not Is_Finite (T) then
         return (Ok => False, Err => Invalid_Input_Value);
      end if;
      declare
         Mean_Df : constant Long_Float := M.Mean + M.R_Mean * T;
         A_Factor : Long_Float := 1.0 - M.C1 * T;
         E_Loss : Long_Float := M.Bstar * M.C4 * T;
         Longitude : Long_Float := 1.5 * M.C1 * T * T;
      begin
         Mean := Mean_Df;
         Arg := M.Arg + M.R_Arg * T;
         Node := M.Node + M.R_Node * T + M.R_Node_Drag * T * T;
         if not M.Simple then
            declare
               Shift : constant Long_Float := M.D_Arg * T
                 + M.D_Mean * ((1.0 + M.Eta * Cos (Mean_Df)) ** 3
                               - (1.0 + M.Eta * Cos (M.Mean)) ** 3);
            begin
               Mean := Mean + Shift;
               Arg := Arg - Shift;
            end;
            A_Factor := A_Factor - T * T * (M.D2 + T * (M.D3 + T * M.D4));
            E_Loss := E_Loss + M.Bstar * M.C5 * (Sin (Mean) - Sin (M.Mean));
            Longitude := Longitude + T * T * T * (M.T3 + T * (M.T4 + T *
               M.T5));
         end if;
         A := M.A * A_Factor * A_Factor;
         if not Is_Finite (A) or else A_Factor <= 0.0 or else A <= 0.0 then
            return (Ok => False, Err => Decayed_Satellite);
         end if;
         E := M.E - E_Loss;
         if not Is_Finite (E) or else E < -0.001 or else E >= 1.0 then
            return (Ok => False, Err => Eccentricity_Out_Of_Range);
         end if;
         E := Long_Float'Max (E, 1.0E-6);
         Mean := Fmod (Mean + M.N * Longitude, Tau);
         Arg := Fmod (Arg, Tau);
         Node := Fmod (Node, Tau);
         N := M.Xke / A ** 1.5;
      end;
      declare
         C : constant Long_Float := Cos (M.I);
         S : constant Long_Float := Sin (M.I);
         Invp : constant Long_Float := 1.0 / (A * (1.0 - E * E));
         Divisor : constant Long_Float :=
           (if abs (1.0 + C) > 1.5E-12 then 1.0 + C else 1.5E-12);
         Ax : constant Long_Float := E * Cos (Arg);
         Ay : constant Long_Float := E * Sin (Arg) - 0.5 * M.J3 / M.J2 * S *
            Invp;
         U : constant Long_Float :=
           Fmod (Mean + Arg - 0.25 * M.J3 / M.J2 * S * (3.0 + 5.0 * C)
                 / Divisor * Ax * Invp, Tau);
         Ea : Long_Float := U;
         Converged : Boolean := False;
      begin
         for Step in 1 .. 20 loop
            declare
               Sv : constant Long_Float := Sin (Ea);
               Cv : constant Long_Float := Cos (Ea);
               D : constant Long_Float :=
                 Long_Float'Min
                   (Long_Float'Max ((U - Ay * Cv + Ax * Sv - Ea) / (1.0 - Ay *
                      Sv - Ax * Cv),
                                    -0.95), 0.95);
            begin
               Ea := Ea + D;
               if abs D <= 1.0E-12 then
                  Converged := True;
                  exit;
               end if;
            end;
         end loop;
         if not Converged then
            return (Ok => False, Err => No_Convergence_Kind);
         end if;
         declare
            Se : constant Long_Float := Sin (Ea);
            Ce : constant Long_Float := Cos (Ea);
            Ecos : constant Long_Float := Ax * Ce + Ay * Se;
            Esin : constant Long_Float := Ax * Se - Ay * Ce;
            Beta2 : constant Long_Float := 1.0 - Ax * Ax - Ay * Ay;
            P : constant Long_Float := A * Beta2;
         begin
            if not Is_Finite (P) or else P <= 0.0 then
               return (Ok => False, Err => Eccentricity_Out_Of_Range);
            end if;
            declare
               R : constant Long_Float := A * (1.0 - Ecos);
               Beta : constant Long_Float := Sqrt (Beta2);
               Cosu : constant Long_Float := A / R * (Ce - Ax + Ay * Esin /
                  (1.0 + Beta));
               Sinu : constant Long_Float := A / R * (Se - Ay - Ax * Esin /
                  (1.0 + Beta));
               Sd : constant Long_Float := 2.0 * Sinu * Cosu;
               Cd : constant Long_Float := 1.0 - 2.0 * Sinu * Sinu;
               K2p : constant Long_Float := 0.5 * M.J2 / P;
               K2p2 : constant Long_Float := K2p / P;
               Radius : constant Long_Float :=
                 R * (1.0 - 1.5 * K2p2 * Beta * (3.0 * C * C - 1.0))
                 + 0.5 * K2p * (1.0 - C * C) * Cd;
            begin
               if not Is_Finite (Radius) or else Radius < 1.0 then
                  return (Ok => False, Err => Decayed_Satellite);
               end if;
               declare
                  Uk : constant Long_Float :=
                    Arctan (Sinu, Cosu) - 0.25 * K2p2 * (7.0 * C * C - 1.0) *
                       Sd;
                  Nd : constant Long_Float := Node + 1.5 * K2p2 * C * Sd;
                  Inc : constant Long_Float := M.I + 1.5 * K2p2 * C * S * Cd;
                  Radial : constant Long_Float :=
                    M.Xke * Sqrt (A) * Esin / R - K2p * N * (1.0 - C * C) * Sd;
                  Transverse : constant Long_Float :=
                    M.Xke * Sqrt (P) / R
                    + K2p * N * ((1.0 - C * C) * Cd + 1.5 * (3.0 * C * C -
                       1.0));
                  Su : constant Long_Float := Sin (Uk);
                  Cu : constant Long_Float := Cos (Uk);
                  Sn : constant Long_Float := Sin (Nd);
                  Cn : constant Long_Float := Cos (Nd);
                  Si : constant Long_Float := Sin (Inc);
                  Ci : constant Long_Float := Cos (Inc);
                  Dir : constant Vector :=
                    [Cn * Cu - Sn * Ci * Su, Sn * Cu + Cn * Ci * Su, Si * Su];
                  Tan_V : constant Vector :=
                    [-Cn * Su - Sn * Ci * Cu, -Sn * Su + Cn * Ci * Cu, Si *
                       Cu];
                  Result : State;
               begin
                  for K in 1 .. 3 loop
                     Result.R (K) := Dir (K) * Radius * M.Radius;
                     Result.V (K) := (Radial * Dir (K) + Transverse * Tan_V
                        (K))
                       * (M.Radius / 60.0);
                     if not Is_Finite (Result.R (K))
                       or else not Is_Finite (Result.V (K))
                     then
                        return (Ok => False, Err => Invalid_Input_Value);
                     end if;
                  end loop;
                  return (Ok => True, Value => Result);
               end;
            end;
         end;
      end;
   end Sgp4_Propagate;
end Ricemath_Orbit.Sgp4;
