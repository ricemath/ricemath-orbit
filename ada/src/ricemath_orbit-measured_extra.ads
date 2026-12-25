--  Measured forms of the remaining C uncertainty functions: the same names
--  as in the plain packages, with Measured inputs in plain argument order.
--  The value is the plain result. The gradient comes from forward-mode dual
--  numbers over the formulas (written here, not taken from C).
--  SPARK_Mode is Off: float arithmetic is not proved.
with Ricemath_Orbit.Classical;
with Ricemath_Orbit.Equinoctial;
with Ricemath_Orbit.Kepler;
with Ricemath_Orbit.Maneuver;
with Ricemath_Orbit.Types;
with Ricemath_Orbit.Uncertain;

generic
   type Real is digits <>;
   with package Man is new Ricemath_Orbit.Maneuver (Real, others => <>);
   with package Ty is new Ricemath_Orbit.Types (Real);
   with package K is new Ricemath_Orbit.Kepler (Real);
   with package Cl is new Ricemath_Orbit.Classical (Real, Ty, K, others => <>);
   with package Eq is new Ricemath_Orbit.Equinoctial (Real, Ty, others => <>);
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

   --  The anomaly functions have a gradient for e < 1 (an ellipse); for
   --  e >= 1 they return an Invalid_Input error named "e".
   function True_From_Mean
     (Mean_Anomaly, E : Measured; Corr : U.Correlation := U.Identity)
      return U.Propagated;
   function Time_Of_Flight
     (P, E, Nu1, Nu2, Mu : Measured; Corr : U.Correlation := U.Identity)
      return U.Propagated;
   function True_At_Time
     (P, E, Nu0, Dt, Mu : Measured; Corr : U.Correlation := U.Identity)
      return U.Propagated;

   type Delaunay_Propagated (Ok : Boolean := True) is record
      case Ok is
         when True  => Big_L, Big_G, Big_H, L, G, H : U.Propagated;
         when False => Err : Ricemath_Orbit.Error;
      end case;
   end record;

   type Classical_Propagated (Ok : Boolean := True) is record
      case Ok is
         when True  => P, E, I, Raan, Argp, Nu : U.Propagated;
         when False => Err : Ricemath_Orbit.Error;
      end case;
   end record;

   function Classical_To_Delaunay
     (P, E, I, Raan, Argp, Nu, Mu : Measured;
      Corr : U.Correlation := U.Identity) return Delaunay_Propagated;
   function Delaunay_To_Classical
     (Big_L, Big_G, Big_H, L, G, H, Mu : Measured;
      Corr : U.Correlation := U.Identity) return Classical_Propagated;

   type Vector_Propagated is array (1 .. 3) of U.Propagated;

   type State_Propagated (Ok : Boolean := True) is record
      case Ok is
         when True  => R, V : Vector_Propagated;
         when False => Err : Ricemath_Orbit.Error;
      end case;
   end record;

   function Classical_To_State
     (P, E, I, Raan, Argp, Nu, Mu : Measured;
      Corr : U.Correlation := U.Identity) return State_Propagated;
   function Equinoctial_To_State
     (P, F, G, H, K, L, Mu : Measured; Corr : U.Correlation := U.Identity)
      return State_Propagated;

end Ricemath_Orbit.Measured_Extra;
