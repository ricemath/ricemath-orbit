--  Measured forms of the anomaly functions: the same names as in
--  Ricemath_Orbit.Anomaly, with Measured inputs and a Propagated result.
--  SPARK_Mode is Off: float arithmetic is not proved.
with Ricemath_Orbit.Anomaly;
with Ricemath_Orbit.Uncertain;

generic
   type Real is digits <>;
   with package A is new Ricemath_Orbit.Anomaly (Real);
   with package U is new Ricemath_Orbit.Uncertain (Real);
package Ricemath_Orbit.Measured_Anomaly with SPARK_Mode => Off is

   subtype Measured is U.Measured;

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

end Ricemath_Orbit.Measured_Anomaly;
