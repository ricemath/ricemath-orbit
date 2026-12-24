--  Anomaly conversions of an ellipse (0 <= e < 1) and a hyperbola (e > 1),
--  the port of src/anomaly.rs. An error is a value, not an exception.
--  SPARK_Mode is Off: float arithmetic and math functions are not proved.
with Ricemath_Orbit.Uncertain;

generic
   type Real is digits <>;
package Ricemath_Orbit.Anomaly with SPARK_Mode => Off is

   package U is new Ricemath_Orbit.Uncertain (Real);
   subtype Measured is U.Measured;

   type Result (Ok : Boolean := True) is record
      case Ok is
         when True  => Value : Real := 0.0;
         when False => Err   : Ricemath_Orbit.Error;
      end case;
   end record;

   function True_From_Eccentric (Eccentric_Anomaly, E : Real) return Result;
   --  nu = E + 2 atan2 (beta sin E, (1 - beta) + 2 beta sin^2 (E / 2)),
   --  beta = e / (1 + sqrt (1 - e^2)). Angles in radians, 0 <= e < 1.
   --  Errors: Invalid_Input "eccentric_anomaly" (not finite), "e" (range);
   --  No_Value when the result is not finite.

   function Eccentric_From_True (True_Anomaly, E : Real) return Result;
   --  E = nu - 2 atan2 (beta sin nu, (1 - beta) + 2 beta cos^2 (nu / 2)).
   --  Radians, 0 <= e < 1. Errors: Invalid_Input "true_anomaly", "e";
   --  No_Value when the result is not finite.

   function Mean_From_Eccentric (Eccentric_Anomaly, E : Real) return Result;
   --  M = E - e sin E; for |E| <= 1: M = (1 - e) E + e (E - sin E) (series).
   --  Radians, 0 <= e < 1. Errors: Invalid_Input "eccentric_anomaly", "e";
   --  No_Value when the result is not finite.

   function True_From_Hyperbolic (Hyperbolic_Anomaly, E : Real) return Result;
   --  nu = 2 atan2 (sqrt (e + 1) tanh (H / 2), sqrt (e - 1)). Radians, e > 1.
   --  Errors: Invalid_Input "hyperbolic_anomaly", "e";
   --  No_Value when the result is not finite.

   function Hyperbolic_From_True (True_Anomaly, E : Real) return Result;
   --  H = 2 atanh (sqrt (e - 1) tan (nu / 2) / sqrt (e + 1)). Radians, e > 1.
   --  Errors: Invalid_Input "true_anomaly", "e"; No_Value at or beyond an
   --  asymptote, or when the result is not finite.

   function Mean_From_Hyperbolic (Hyperbolic_Anomaly, E : Real) return Result;
   --  M = e sinh H - H; for |H| <= 1: M = (e - 1) H + e (sinh H - H) (series).
   --  Radians, e > 1. Errors: Invalid_Input "hyperbolic_anomaly", "e";
   --  No_Value when the result is not finite.


   --  Measured overloads: the same names, inputs in plain argument order.
   --  Corr is the correlation of the inputs in that order (omitted: identity).
   --  Errors of the plain call are returned unchanged; a bad std_dev is an
   --  Invalid_Input error named "std_dev". The outputs carry the note
   --  near_limit when an input interval of 2 std_dev leaves its range.

   function True_From_Eccentric
     (Eccentric_Anomaly, E : Measured; Corr : U.Correlation := U.Identity)
      return U.Propagated;
   function Eccentric_From_True
     (True_Anomaly, E : Measured; Corr : U.Correlation := U.Identity)
      return U.Propagated;
   function Mean_From_Eccentric
     (Eccentric_Anomaly, E : Measured; Corr : U.Correlation := U.Identity)
      return U.Propagated;
   function True_From_Hyperbolic
     (Hyperbolic_Anomaly, E : Measured; Corr : U.Correlation := U.Identity)
      return U.Propagated;
   function Hyperbolic_From_True
     (True_Anomaly, E : Measured; Corr : U.Correlation := U.Identity)
      return U.Propagated;
   function Mean_From_Hyperbolic
     (Hyperbolic_Anomaly, E : Measured; Corr : U.Correlation := U.Identity)
      return U.Propagated;

   function Odd_Tail (X, Sign : Real) return Real;
   --  The series sum k = 1 .. 10 of Sign^(k+1) ... X^(2k+1) / (2k+1)!,
   --  that is X - sin X for Sign = -1 and sinh X - X for Sign = 1.
   --  Public so that the tests can check it.

end Ricemath_Orbit.Anomaly;
