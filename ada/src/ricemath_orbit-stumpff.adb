with Ricemath_Orbit.Float_Ops;

package body Ricemath_Orbit.Stumpff with SPARK_Mode => Off is

   package Ops is new Ricemath_Orbit.Float_Ops (Real);

   function Finite_Value (V : Real) return Result is
     (if Ops.Is_Finite (V) then (Ok => True, Value => V)
      else (Ok => False,
            Err => No_Value_Error
                     ("the result is not a finite value of the type")));

   function Series (Psi : Real; First : Positive) return Real is
      Fact : Real := 1.0;
      Term : Real;
      Sum  : Real;
   begin
      for J in 2 .. First loop
         Fact := Fact * Real (J);
      end loop;
      Term := 1.0 / Fact;
      Sum := Term;
      for K in 1 .. 12 loop
         declare
            N : constant Positive := 2 * K + First;
         begin
            Term := Term * (-Psi) / Real ((N - 1) * N);
            Sum := Sum + Term;
         end;
      end loop;
      return Sum;
   end Series;

   function C3_Large (X, S : Real) return Real is
      --  Veltkamp split constant 2^ceil (p / 2) + 1 for p mantissa digits.
      Split : Real := 1.0;
      C, Hi, Lo, P, Q, D, E, R : Real;
   begin
      for Count in 1 .. (Real'Machine_Mantissa + 1) / 2 loop
         Split := Split * 2.0;
      end loop;
      Split := Split + 1.0;
      C := Split * S;
      Hi := C - (C - S);
      Lo := S - Hi;
      --  Dekker: s * s = p + q exactly.
      P := S * S;
      Q := ((Hi * Hi - P) + 2.0 * Hi * Lo) + Lo * Lo;
      --  x - p is exact (Sterbenz), so d = sqrt (x) - s to first order.
      D := ((X - P) - Q) / (2.0 * S);
      E := Ops.Exp (S * 0.5);
      R := E * (E / (X * S) * 0.5);
      return R + R * (D - D / S);
   end C3_Large;

   function Stumpff_C2 (Psi : Real) return Result is
      S, H : Real;
   begin
      if not Ops.Is_Finite (Psi) then
         return (Ok => False,
                 Err => Invalid_Input_Error ("psi", "must be finite"));
      end if;
      if Ops.Abs_Of (Psi) <= 1.0 then
         return Finite_Value (Series (Psi, 2));
      end if;
      S := Ops.Sqrt (Ops.Abs_Of (Psi));
      if Psi > 0.0 then
         H := Ops.Sin (S * 0.5) / S;
      else
         H := Ops.Sinh (S * 0.5) / S;
      end if;
      return Finite_Value (2.0 * H * H);
   end Stumpff_C2;

   function Stumpff_C3 (Psi : Real) return Result is
      S, Sh : Real;
   begin
      if not Ops.Is_Finite (Psi) then
         return (Ok => False,
                 Err => Invalid_Input_Error ("psi", "must be finite"));
      end if;
      if Ops.Abs_Of (Psi) <= 1.0 then
         return Finite_Value (Series (Psi, 3));
      end if;
      S := Ops.Sqrt (Ops.Abs_Of (Psi));
      if Psi > 0.0 then
         return Finite_Value ((S - Ops.Sin (S)) / (Psi * S));
      end if;
      Sh := Ops.Sinh (S);
      if Ops.Is_Finite (Sh) then
         return Finite_Value ((Sh - S) / ((-Psi) * S));
      end if;
      return Finite_Value (C3_Large (-Psi, S));
   end Stumpff_C3;

end Ricemath_Orbit.Stumpff;
