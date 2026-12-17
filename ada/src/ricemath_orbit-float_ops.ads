--  The float helpers of src/float.rs (the Rust Float trait),
--  generic over the float type.
--  The math functions come from Ada.Numerics.Generic_Elementary_Functions.
--  SPARK_Mode is Off: float arithmetic and NaN values are not proved.
generic
   type Real is digits <>;
package Ricemath_Orbit.Float_Ops with SPARK_Mode => Off is

   function Epsilon return Real;
   --  The machine epsilon of the Rust type: 2**(-23) or 2**(-52).

   function NaN return Real;
   function Infinity return Real;

   function Is_Finite (X : Real) return Boolean;
   function Is_NaN (X : Real) return Boolean;

   function F_Min (A, B : Real) return Real;
   --  B when A is NaN, as the Rust trait method does.
   function F_Max (A, B : Real) return Real;

   function Abs_Of (X : Real) return Real;
   function Copysign (X, S : Real) return Real;
   function Round (X : Real) return Real;
   --  Half away from zero.
   function Sqrt (X : Real) return Real;
   function Cbrt (X : Real) return Real;
   function Hypot (X, Y : Real) return Real;
   function Exp (X : Real) return Real;
   function Expm1 (X : Real) return Real;
   function Ln (X : Real) return Real;
   function Ln1p (X : Real) return Real;
   function Sin (X : Real) return Real;
   function Cos (X : Real) return Real;
   function Tan (X : Real) return Real;
   function Asin (X : Real) return Real;
   function Acos (X : Real) return Real;
   function Atan (X : Real) return Real;
   function Atan2 (Y, X : Real) return Real;
   function Sinh (X : Real) return Real;
   function Cosh (X : Real) return Real;
   function Tanh (X : Real) return Real;
   function Asinh (X : Real) return Real;
   function Atanh (X : Real) return Real;

end Ricemath_Orbit.Float_Ops;
