--  The Stumpff functions c2 and c3 of the universal-variable formulation,
--  the port of src/stumpff.rs. An error is a value, not an exception.
--  SPARK_Mode is Off: float arithmetic and math functions are not proved.
generic
   type Real is digits <>;
package Ricemath_Orbit.Stumpff with SPARK_Mode => Off is

   type Result (Ok : Boolean := True) is record
      case Ok is
         when True  => Value : Real := 0.0;
         when False => Err   : Ricemath_Orbit.Error;
      end case;
   end record;

   function Stumpff_C2 (Psi : Real) return Result;
   --  c2 (psi) = sum (-psi)^k / (2k + 2)!  (k = 0 .. 12 when |psi| <= 1);
   --  psi > 1, s = sqrt (psi): 2 (sin (s / 2) / s)^2;
   --  psi < -1, s = sqrt (-psi): 2 (sinh (s / 2) / s)^2. psi is
   --  dimensionless. Errors: Invalid_Input "psi" (not finite);
   --  No_Value when the result is above the largest value of the type.

   function Stumpff_C3 (Psi : Real) return Result;
   --  c3 (psi) = sum (-psi)^k / (2k + 3)!  (k = 0 .. 12 when |psi| <= 1);
   --  psi > 1: (s - sin s) / (psi s); psi < -1: (sinh s - s) / (-psi s),
   --  and exp (s) / (2 s^3) when sinh s is not finite. psi is
   --  dimensionless. Errors: Invalid_Input "psi" (not finite);
   --  No_Value when the result is above the largest value of the type.

   function Series (Psi : Real; First : Positive) return Real;
   --  sum k = 0 .. 12 of (-psi)^k / (2k + First)! for First 2 or 3.
   --  Public so that the tests can check it.

   function C3_Large (X, S : Real) return Real;
   --  c3 (-x) = exp (s) / (2 s^3), s = sqrt (x) rounded, with the rounding
   --  error of s found by a Dekker product. Public for the tests.

end Ricemath_Orbit.Stumpff;
