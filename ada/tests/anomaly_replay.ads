--  Replay of the six anomaly functions in one float type (test code).
with Ricemath_Orbit.Anomaly;

generic
   type Real is digits <>;
   with package A is new Ricemath_Orbit.Anomaly (Real);
package Anomaly_Replay is
   function Run_All (File : String) return Natural;
   --  The number of failed fixture rows of the six functions in File.
end Anomaly_Replay;
