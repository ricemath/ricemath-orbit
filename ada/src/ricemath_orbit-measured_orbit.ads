--  Measured forms of the Kepler, equinoctial, J2 and maneuver functions:
--  the same names as in the plain packages, with Measured inputs in plain
--  argument order and a Propagated result. SPARK_Mode is Off: float
--  arithmetic is not proved. Corr is the correlation of the inputs in that
--  order (omitted: identity). Errors of the plain call are returned
--  unchanged; a bad std_dev is an Invalid_Input error named "std_dev".
--  An input interval of 2 std_dev that leaves the range of an input gives
--  the note near_limit. A pole or a corner gives an unavailable output.
with Interfaces;
with Ricemath_Orbit.Equinoctial;
with Ricemath_Orbit.J2;
with Ricemath_Orbit.Kepler;
with Ricemath_Orbit.Maneuver;
with Ricemath_Orbit.Classical;
with Ricemath_Orbit.Uncertain;

generic
   type Real is digits <>;
   with package K is new Ricemath_Orbit.Kepler (Real);
   with package Eq is new Ricemath_Orbit.Equinoctial (Real, others => <>);
   with package J is new Ricemath_Orbit.J2 (Real, others => <>);
   with package Man is new Ricemath_Orbit.Maneuver (Real, others => <>);
   with package Cl is new Ricemath_Orbit.Classical (Real, others => <>);
   with package U is new Ricemath_Orbit.Uncertain (Real);
package Ricemath_Orbit.Measured_Orbit with SPARK_Mode => Off is

   subtype Measured is U.Measured;

   function Eccentric_From_Mean
     (Mean_Anomaly, E : Measured; Corr : U.Correlation := U.Identity)
      return U.Propagated;
   function Hyperbolic_From_Mean
     (Mean_Anomaly, E : Measured; Corr : U.Correlation := U.Identity)
      return U.Propagated;
   function Parabolic_Mean_From_True
     (True_Anomaly : Measured; Corr : U.Correlation := U.Identity)
      return U.Propagated;
   function Flight_Path_Angle
     (E, Nu : Measured; Corr : U.Correlation := U.Identity)
      return U.Propagated;
   function Combined_Plane_Change
     (V1, V2, Angle : Measured; Corr : U.Correlation := U.Identity)
      return U.Propagated;
   function Departure_Delta_V
     (R, V_Inf, Mu : Measured; Corr : U.Correlation := U.Identity)
      return U.Propagated;
   function Mean_Longitude_From_True
     (F, G, True_Longitude : Measured; Corr : U.Correlation := U.Identity)
      return U.Propagated;
   function Eccentric_Longitude_From_Mean
     (F, G, Mean_Longitude : Measured; Corr : U.Correlation := U.Identity)
      return U.Propagated;
   function Nodal_Period
     (A, E, I, Mu, J2, R_Eq : Measured;
      Corr : U.Correlation := U.Identity) return U.Propagated;
   function Apsidal_Period
     (A, E, I, Mu, J2, R_Eq : Measured;
      Corr : U.Correlation := U.Identity) return U.Propagated;

   --  Functions with several outputs return one Propagated per output.
   --  Each has its own gradient over the inputs, in plain argument order.
   type Hohmann_Propagated (Ok : Boolean := True) is record
      case Ok is
         when True  => Dv1, Dv2, Tof : U.Propagated;
         when False => Err : Ricemath_Orbit.Error;
      end case;
   end record;

   type J2_Rates_Propagated (Ok : Boolean := True) is record
      case Ok is
         when True  => Raan_Dot, Argp_Dot, Mean_Anomaly_Dot : U.Propagated;
         when False => Err : Ricemath_Orbit.Error;
      end case;
   end record;

   function Hohmann
     (R1, R2, Mu : Measured; Corr : U.Correlation := U.Identity)
      return Hohmann_Propagated;
   function J2_Rates
     (A, E, I, Mu, J2, R_Eq : Measured;
      Corr : U.Correlation := U.Identity) return J2_Rates_Propagated;

   --  Second half of the list of C uncertainty functions.
   function Radius_At_True
     (P, E, Nu : Measured; Corr : U.Correlation := U.Identity)
      return U.Propagated;
   function Speed_At_True
     (P, E, Nu, Mu : Measured; Corr : U.Correlation := U.Identity)
      return U.Propagated;
   function True_At_Radius
     (P, E, R : Measured; Corr : U.Correlation := U.Identity)
      return U.Propagated;
   function Plane_Change
     (V, Angle : Measured; Corr : U.Correlation := U.Identity)
      return U.Propagated;
   function Rendezvous_Phase_Angle
     (R1, R2, Mu : Measured; Corr : U.Correlation := U.Identity)
      return U.Propagated;
   function True_From_Parabolic_Mean
     (Mean_Anomaly : Measured; Corr : U.Correlation := U.Identity)
      return U.Propagated;
   function Sun_Synchronous_Inclination
     (A, E, Raan_Dot, Mu, J2, R_Eq : Measured;
      Corr : U.Correlation := U.Identity) return U.Propagated;
   function Sun_Synchronous_Semi_Major_Axis
     (E, I, Raan_Dot, Mu, J2, R_Eq : Measured;
      Corr : U.Correlation := U.Identity) return U.Propagated;
   function True_Longitude_From_Mean
     (F, G, Mean_Longitude : Measured; Corr : U.Correlation := U.Identity)
      return U.Propagated;
   function Stumpff_C2
     (Psi : Measured; Corr : U.Correlation := U.Identity)
      return U.Propagated;
   function Stumpff_C3
     (Psi : Measured; Corr : U.Correlation := U.Identity)
      return U.Propagated;
   function Phasing
     (R, Phase : Measured; Revs : Interfaces.Unsigned_32; Mu : Measured;
      Corr : U.Correlation := U.Identity) return Hohmann_Propagated;
   --  Revs is exact. Corr covers r, phase, mu, in that order. Dv1 = Dv2.

end Ricemath_Orbit.Measured_Orbit;
