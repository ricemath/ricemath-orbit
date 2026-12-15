with Ada.Numerics;
with Ada.Numerics.Generic_Elementary_Functions;

package body Ricemath_Orbit.Float_Ops with SPARK_Mode => Off is

   package EF is new Ada.Numerics.Generic_Elementary_Functions (Real);

   function Zero return Real is
      Z : Real := 0.0 with Volatile;
   begin
      Z := Z + 0.0;
      return Z;
   end Zero;
   --  A run-time zero: the compiler cannot fold 1/0 or 0/0.

   function Epsilon return Real is
     (if Real'Digits <= 6 then Real'Scaling (1.0, -23)
      else Real'Scaling (1.0, -52));

   function NaN return Real is (Zero / Zero);

   function Infinity return Real is
      One : constant Real := 1.0;
   begin
      return One / Zero;
   end Infinity;

   function Is_NaN (X : Real) return Boolean is (X /= X);

   function Is_Finite (X : Real) return Boolean is
     (X = X and then X >= -Real'Last and then X <= Real'Last);

   function F_Min (A, B : Real) return Real is (if A < B then A else B);
   function F_Max (A, B : Real) return Real is (if A > B then A else B);

   function Abs_Of (X : Real) return Real is (abs X);
   function Copysign (X, S : Real) return Real is (Real'Copy_Sign (X, S));

   function Round (X : Real) return Real is
     (if Is_Finite (X) then Real'Rounding (X) else X);

   function Sqrt (X : Real) return Real is
     (if Is_NaN (X) or else X < 0.0 then NaN
      elsif X = Infinity then X
      else EF.Sqrt (X));

   function Cbrt (X : Real) return Real is
      A, Y : Real;
   begin
      if X = 0.0 or else not Is_Finite (X) then
         return X;
      end if;
      A := abs X;
      Y := EF.Exp (EF.Log (A) / 3.0);
      Y := Y - (Y * Y * Y - A) / (3.0 * Y * Y);
      return Copysign (Y, X);
   end Cbrt;

   function Hypot (X, Y : Real) return Real is
      A : constant Real := abs X;
      B : constant Real := abs Y;
      Big : constant Real := F_Max (A, B);
      Small : constant Real := F_Min (A, B);
      Q : Real;
   begin
      if A = Infinity or else B = Infinity then
         return Infinity;
      elsif Is_NaN (A) or else Is_NaN (B) then
         return NaN;
      elsif Big = 0.0 then
         return 0.0;
      end if;
      Q := Small / Big;
      return Big * EF.Sqrt (1.0 + Q * Q);
   end Hypot;

   function Exp (X : Real) return Real is
     (if X = Infinity then X
      elsif X = -Infinity then 0.0
      elsif Is_NaN (X) then X
      elsif X > EF.Log (Real'Last) then Infinity
      else EF.Exp (X));

   function Expm1 (X : Real) return Real is
      U : Real;
   begin
      if not Is_Finite (X) then
         return (if X = -Infinity then -1.0 else Exp (X));
      elsif abs X < 1.0E-5 then
         return X + X * X / 2.0 + X * X * X / 6.0;
      end if;
      U := Exp (X);
      if U = Infinity then
         return U;
      end if;
      return U - 1.0;
   end Expm1;

   function Ln (X : Real) return Real is
     (if Is_NaN (X) or else X < 0.0 then NaN
      elsif X = 0.0 then -Infinity
      elsif X = Infinity then X
      else EF.Log (X));

   function Ln1p (X : Real) return Real is
      U : Real;
   begin
      if Is_NaN (X) or else X < -1.0 then
         return NaN;
      elsif X = -1.0 then
         return -Infinity;
      elsif X = Infinity then
         return X;
      end if;
      U := 1.0 + X;
      if U = 1.0 then
         return X;
      end if;
      return EF.Log (U) * X / (U - 1.0);
   end Ln1p;

   function Sin (X : Real) return Real is
     (if Is_Finite (X) then EF.Sin (X) else NaN);
   function Cos (X : Real) return Real is
     (if Is_Finite (X) then EF.Cos (X) else NaN);
   function Tan (X : Real) return Real is
     (if Is_Finite (X) then EF.Tan (X) else NaN);

   function Asin (X : Real) return Real is
     (if Is_NaN (X) or else abs X > 1.0 then NaN else EF.Arcsin (X));
   function Acos (X : Real) return Real is
     (if Is_NaN (X) or else abs X > 1.0 then NaN else EF.Arccos (X));

   function Atan (X : Real) return Real is
     (if Is_NaN (X) then X
      elsif X = Infinity then EF.Arctan (1.0, 0.0)
      elsif X = -Infinity then -EF.Arctan (1.0, 0.0)
      else EF.Arctan (X));

   function Atan2 (Y, X : Real) return Real is
     (if Is_NaN (Y) or else Is_NaN (X) then NaN
      elsif X = 0.0 and then Y = 0.0 then
        (if Real'Copy_Sign (1.0, X) > 0.0 then Y
         else Copysign (Real (Ada.Numerics.Pi), Y))
      else EF.Arctan (Y, X));

   function Sinh (X : Real) return Real is
     (if Is_Finite (X) then EF.Sinh (X) else X);
   function Cosh (X : Real) return Real is
     (if Is_Finite (X) then EF.Cosh (X) else abs X);
   function Tanh (X : Real) return Real is
     (if Is_NaN (X) then X
      elsif X = Infinity then 1.0
      elsif X = -Infinity then -1.0
      else EF.Tanh (X));

   function Asinh (X : Real) return Real is
      X2 : Real;
   begin
      if not Is_Finite (X) or else X = 0.0 then
         return X;
      elsif abs X < 1.0E-3 then
         --  The Taylor form avoids cancellation in small inverse sinh.
         --  The next term is at most 35*x^9/1152 in this interval.
         X2 := X * X;
         return X + X * X2 * (-1.0 / 6.0 + X2 * (3.0 / 40.0
                    - X2 * (5.0 / 112.0)));
      end if;
      return EF.Arcsinh (X);
   end Asinh;

   function Atanh (X : Real) return Real is
     (if Is_NaN (X) or else abs X > 1.0 then NaN
      elsif X = 1.0 then Infinity
      elsif X = -1.0 then -Infinity
      else EF.Arctanh (X));

end Ricemath_Orbit.Float_Ops;
