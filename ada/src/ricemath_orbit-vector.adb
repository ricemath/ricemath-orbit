with Ricemath_Orbit.Float_Ops;

package body Ricemath_Orbit.Vector with SPARK_Mode => Off is

   package Ops is new Ricemath_Orbit.Float_Ops (Real);

   function Add (A, B : Vec) return Vec is
     ([A (1) + B (1), A (2) + B (2), A (3) + B (3)]);

   function Sub (A, B : Vec) return Vec is
     ([A (1) - B (1), A (2) - B (2), A (3) - B (3)]);

   function Scale (S : Real; A : Vec) return Vec is
     ([S * A (1), S * A (2), S * A (3)]);

   function Dot (A, B : Vec) return Real is
     (A (1) * B (1) + A (2) * B (2) + A (3) * B (3));

   function Cross (A, B : Vec) return Vec is
     ([A (2) * B (3) - A (3) * B (2),
       A (3) * B (1) - A (1) * B (3),
       A (1) * B (2) - A (2) * B (1)]);

   function Norm (A : Vec) return Real is
      M : constant Real :=
        Ops.F_Max (Ops.F_Max (Ops.Abs_Of (A (1)), Ops.Abs_Of (A (2))),
                   Ops.Abs_Of (A (3)));
      X, Y, Z : Real;
   begin
      if Ops.Is_NaN (A (1)) or else Ops.Is_NaN (A (2))
        or else Ops.Is_NaN (A (3))
      then
         return Ops.NaN;
      end if;
      if M = 0.0 or else not Ops.Is_Finite (M) then
         return M;
      end if;
      X := A (1) / M;
      Y := A (2) / M;
      Z := A (3) / M;
      return M * Ops.Sqrt (X * X + Y * Y + Z * Z);
   end Norm;

end Ricemath_Orbit.Vector;
