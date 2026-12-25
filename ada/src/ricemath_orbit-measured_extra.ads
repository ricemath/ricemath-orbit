--  Measured forms of the remaining C uncertainty functions: the same names
--  as in the plain packages, with Measured inputs in plain argument order.
--  The value is the plain result. The gradient comes from forward-mode dual
--  numbers over the formulas (written here, not taken from C).
--  SPARK_Mode is Off: float arithmetic is not proved.
with Ricemath_Orbit.Maneuver;
with Ricemath_Orbit.Uncertain;

generic
   type Real is digits <>;
   with package Man is new Ricemath_Orbit.Maneuver (Real, others => <>);
   with package U is new Ricemath_Orbit.Uncertain (Real);
package Ricemath_Orbit.Measured_Extra with SPARK_Mode => Off is

   subtype Measured is U.Measured;

   type Bielliptic_Propagated (Ok : Boolean := True) is record
      case Ok is
         when True  => Dv1, Dv2, Dv3, Tof : U.Propagated;
         when False => Err : Ricemath_Orbit.Error;
      end case;
   end record;

   function Bielliptic
     (R1, Rb, R2, Mu : Measured; Corr : U.Correlation := U.Identity)
      return Bielliptic_Propagated;

end Ricemath_Orbit.Measured_Extra;
