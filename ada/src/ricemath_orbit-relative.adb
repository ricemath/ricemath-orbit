with Ada.Numerics;
with Ricemath_Orbit.Float_Ops;

package body Ricemath_Orbit.Relative with SPARK_Mode => Off is

   package Ops is new Ricemath_Orbit.Float_Ops (Real);

   Pi : constant Real := Real (Ada.Numerics.Pi);

   function Finite (V : Ty.Vector) return Boolean is
     (Ops.Is_Finite (V (1)) and then Ops.Is_Finite (V (2))
      and then Ops.Is_Finite (V (3)));

   function Mean_Motion_Ok (N : Real) return Boolean is
     (Ops.Is_Finite (N) and then N > 0.0);

   function Bad_N return Ricemath_Orbit.Error is
     (Invalid_Input_Error ("n", "must be finite and greater than 0"));

   function Bad_Vector (Name : String) return Ricemath_Orbit.Error is
     (Invalid_Input_Error (Name, "must have three finite components"));

   function Not_Finite return Ricemath_Orbit.Error is
     (No_Value_Error ("the result is not a finite value of the type"));

   --  sin (X) - X without cancellation: a Maclaurin series for |X| < 1/2.
   function Sin_Minus_Arg (X : Real) return Real is
      X2   : Real;
      Term : Real;
      Sum  : Real;
   begin
      if Ops.Abs_Of (X) >= 0.5 then
         return Ops.Sin (X) - X;
      end if;
      X2 := X * X;
      Term := -(X * X2) / 6.0;
      Sum := Term;
      for K in 2 .. 11 loop
         Term := -Term * X2 / (Real (2 * K) * Real (2 * K + 1));
         Sum := Sum + Term;
      end loop;
      return Sum;
   end Sin_Minus_Arg;

   function Cw_State_Transition (N, T : Real) return Matrix_Result is
      Nt, C, S, Half, Omc, Sn, Kn, Sd : Real;
      M : Matrix6 := [others => [others => 0.0]];
   begin
      if not Mean_Motion_Ok (N) then
         return (Ok => False, Err => Bad_N);
      elsif not Ops.Is_Finite (T) then
         return (Ok => False,
                 Err => Invalid_Input_Error ("t", "must be finite"));
      end if;
      Nt := N * T;
      Sd := Sin_Minus_Arg (Nt);
      C := Ops.Cos (Nt);
      S := Ops.Sin (Nt);
      Half := Ops.Sin (Nt * 0.5);
      Omc := 2.0 * Half * Half;
      Sn := S / N;
      Kn := 2.0 * Omc / N;
      M (1, 1) := 1.0 + 3.0 * Omc;
      M (1, 4) := Sn;
      M (1, 5) := Kn;
      M (2, 1) := 6.0 * Sd;
      M (2, 2) := 1.0;
      M (2, 4) := -Kn;
      M (2, 5) := (Nt + 4.0 * Sd) / N;
      M (3, 3) := C;
      M (3, 6) := Sn;
      M (4, 1) := 3.0 * N * S;
      M (4, 4) := C;
      M (4, 5) := 2.0 * S;
      M (5, 1) := -(6.0 * N * Omc);
      M (5, 4) := -(2.0 * S);
      M (5, 5) := 1.0 - 4.0 * Omc;
      M (6, 3) := -(N * S);
      M (6, 6) := C;
      for I in M'Range (1) loop
         for J in M'Range (2) loop
            if not Ops.Is_Finite (M (I, J)) then
               return (Ok => False, Err => Not_Finite);
            end if;
         end loop;
      end loop;
      return (Ok => True, Value => M);
   end Cw_State_Transition;

   function Cw_Propagate
     (R0, V0 : Ty.Vector; N, T : Real) return State_Result
   is
      S0 : constant array (1 .. 6) of Real :=
        [R0 (1), R0 (2), R0 (3), V0 (1), V0 (2), V0 (3)];
      Out_V : array (1 .. 6) of Real := [others => 0.0];
      Sum : Real;
   begin
      if not Mean_Motion_Ok (N) then
         return (Ok => False, Err => Bad_N);
      elsif not Ops.Is_Finite (T) then
         return (Ok => False,
                 Err => Invalid_Input_Error ("t", "must be finite"));
      elsif not Finite (R0) then
         return (Ok => False, Err => Bad_Vector ("r0"));
      elsif not Finite (V0) then
         return (Ok => False, Err => Bad_Vector ("v0"));
      end if;
      declare
         M : constant Matrix_Result := Cw_State_Transition (N, T);
      begin
         if not M.Ok then
            return (Ok => False, Err => M.Err);
         end if;
         for I in 1 .. 6 loop
            Sum := 0.0;
            for J in 1 .. 6 loop
               Sum := Sum + M.Value (I, J) * S0 (J);
            end loop;
            if not Ops.Is_Finite (Sum) then
               return (Ok => False, Err => Not_Finite);
            end if;
            Out_V (I) := Sum;
         end loop;
      end;
      return (Ok => True,
              Value => (R => [Out_V (1), Out_V (2), Out_V (3)],
                        V => [Out_V (4), Out_V (5), Out_V (6)]));
   end Cw_Propagate;

   function Cw_Two_Impulse
     (R0, V0 : Ty.Vector; N, Tof : Real) return Two_Impulse_Result
   is
      Nt, C, S, Half, Omc, Limit, Det, B11, B12, B22, Det_B : Real;
      P0, P1, Wx, Wy, Wz, Ax, Ay, Az : Real;
      Z : Two_Impulse;
   begin
      if not Mean_Motion_Ok (N) then
         return (Ok => False, Err => Bad_N);
      elsif not (Ops.Is_Finite (Tof) and then Tof > 0.0) then
         return (Ok => False,
                 Err => Invalid_Input_Error
                   ("tof", "must be finite and greater than 0"));
      elsif not Finite (R0) then
         return (Ok => False, Err => Bad_Vector ("r0"));
      elsif not Finite (V0) then
         return (Ok => False, Err => Bad_Vector ("v0"));
      end if;
      Nt := N * Tof;
      C := Ops.Cos (Nt);
      S := Ops.Sin (Nt);
      Half := Ops.Sin (Nt * 0.5);
      Omc := 2.0 * Half * Half;
      Limit := Ops.Sqrt (Ops.Epsilon);
      Det := 8.0 * Omc - 3.0 * Nt * S;
      if (Nt > 1.0
          and then (Ops.Abs_Of (Det) <= Limit or else Ops.Abs_Of (S) <= Limit))
        or else S = 0.0
      then
         return (Ok => False,
                 Err => No_Value_Error
                   ("the position block is singular at this flight time"));
      end if;
      B11 := S / N;
      B12 := 2.0 * Omc / N;
      B22 := (4.0 * S - 3.0 * Nt) / N;
      Det_B := Det / (N * N);
      P0 := -((4.0 - 3.0 * C) * R0 (1));
      P1 := -(6.0 * (S - Nt) * R0 (1) + R0 (2));
      Wx := (B22 * P0 - B12 * P1) / Det_B;
      Wy := (B12 * P0 + B11 * P1) / Det_B;
      Wz := -(C * R0 (3)) * N / S;
      Ax := 3.0 * N * S * R0 (1) + C * Wx + 2.0 * S * Wy;
      Ay := -(6.0 * N * Omc) * R0 (1) - 2.0 * S * Wx + (4.0 * C - 3.0) * Wy;
      Az := -(N * S) * R0 (3) + C * Wz;
      Z.Dv1 := [Wx - V0 (1), Wy - V0 (2), Wz - V0 (3)];
      Z.Dv2 := [-Ax, -Ay, -Az];
      if not Finite (Z.Dv1) or else not Finite (Z.Dv2) then
         return (Ok => False, Err => Not_Finite);
      end if;
      return (Ok => True, Value => Z);
   end Cw_Two_Impulse;

   function Hill_Drift_Per_Orbit (Da : Real) return Result is
      V : Real;
   begin
      if not Ops.Is_Finite (Da) then
         return (Ok => False,
                 Err => Invalid_Input_Error ("da", "must be finite"));
      end if;
      V := -(3.0 * Pi * Da);
      return (if Ops.Is_Finite (V) then (Ok => True, Value => V)
              else (Ok => False, Err => Not_Finite));
   end Hill_Drift_Per_Orbit;

   function Hill_Drift_Rate (N, Da : Real) return Result is
      V : Real;
   begin
      if not Mean_Motion_Ok (N) then
         return (Ok => False, Err => Bad_N);
      elsif not Ops.Is_Finite (Da) then
         return (Ok => False,
                 Err => Invalid_Input_Error ("da", "must be finite"));
      end if;
      V := -(3.0 * 0.5 * N * Da);
      return (if Ops.Is_Finite (V) then (Ok => True, Value => V)
              else (Ok => False, Err => Not_Finite));
   end Hill_Drift_Rate;

end Ricemath_Orbit.Relative;
