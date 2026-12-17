--  Kepler's equation and time of flight, the port of src/kepler.rs.
--  An error is a value, not an exception.
--  SPARK_Mode is Off: float arithmetic and math functions are not proved.
generic
   type Real is digits <>;
package Ricemath_Orbit.Kepler with SPARK_Mode => Off is

   type Result (Ok : Boolean := True) is record
      case Ok is
         when True  => Value : Real := 0.0;
         when False => Err   : Ricemath_Orbit.Error;
      end case;
   end record;

   generic
      with function F (X : Real) return Real;
      with function Df (X : Real) return Real;
   function Newton (Lo, Hi : Real) return Result;
   --  Safeguarded Newton step on the bracket [Lo, Hi], F increasing, the
   --  start at Hi, at most 100 steps. A step outside the bracket becomes
   --  the midpoint. Ends on F = 0 or |step| <= 2 eps next.
   --  Errors: No_Convergence when the step limit is reached.

   function Eccentric_From_Mean (Mean_Anomaly, E : Real) return Result;
   --  Solves M = E - e sin E on [-pi, pi] after the removal of whole turns;
   --  the turns are added back. Radians, 0 <= e < 1.
   --  Errors: Invalid_Input "mean_anomaly", "e"; No_Convergence; No_Value.

   function Hyperbolic_From_Mean (Mean_Anomaly, E : Real) return Result;
   --  Solves M = e sinh H - H with a bracket and Newton steps. Radians,
   --  e > 1. Errors: Invalid_Input "mean_anomaly", "e"; No_Convergence;
   --  No_Value when a value is not finite.

   function True_From_Parabolic_Mean (Mean_Anomaly : Real) return Result;
   --  Barker's equation: nu = 2 atan (D), D = 2 sinh (asinh (3 M / 2) / 3).
   --  Radians. Errors: Invalid_Input "mean_anomaly"; No_Value.

   function Parabolic_Mean_From_True (True_Anomaly : Real) return Result;
   --  M = D + D^3 / 3, D = tan (nu / 2), sign of nu. Radians, |nu| <= pi.
   --  Errors: Invalid_Input "true_anomaly"; No_Value at |nu| >= pi.

   function True_From_Mean (Mean_Anomaly, E : Real) return Result;
   --  Ellipse (e < 1), parabola (e = 1) or hyperbola (e > 1). Radians.
   --  Errors: Invalid_Input "mean_anomaly", "e" (finite, at least 0), and
   --  the errors of the branch used.

   function Time_Of_Flight (P, E, Nu1, Nu2, Mu : Real) return Result;
   --  Time from true anomaly nu1 to nu2 on a conic with semi-latus rectum
   --  p, in the time unit of mu. For an ellipse the result is in [0, T).
   --  Errors: Invalid_Input "p", "e", "mu", "nu1", "nu2"; errors of the
   --  anomaly conversions; No_Value when not finite.

   function True_At_Time (P, E, Nu0, Dt, Mu : Real) return Result;
   --  True anomaly after the time dt from nu0, wrapped to (-pi, pi].
   --  Errors: Invalid_Input "p", "e", "mu", "nu0", "dt"; errors of the
   --  conversions; No_Value when not finite.

end Ricemath_Orbit.Kepler;
