--  First-order J2 secular rates and related periods, the port of src/j2.rs.
--  An error is a value, not an exception.
--  SPARK_Mode is Off: float arithmetic and math functions are not proved.
with Ricemath_Orbit.Types;

generic
   type Real is digits <>;
   with package Ty is new Ricemath_Orbit.Types (Real);
package Ricemath_Orbit.J2 with SPARK_Mode => Off is

   type Result (Ok : Boolean := True) is record
      case Ok is
         when True  => Value : Real := 0.0;
         when False => Err   : Ricemath_Orbit.Error;
      end case;
   end record;

   type Rates_Result (Ok : Boolean := True) is record
      case Ok is
         when True  => Rates : Ty.J2_Rates;
         when False => Err   : Ricemath_Orbit.Error;
      end case;
   end record;

   function J2_Rates (A, E, I, Mu, J2, R_Eq : Real) return Rates_Result;
   --  n = sqrt (mu / a) / a, K = 3 n J2 (r_eq / p)^2 / 2, p = a (1 - e^2).
   --  raan_dot = -K cos i; argp_dot = K (5 cos^2 i - 1) / 2;
   --  mean_anomaly_dot = n + K eta (3 cos^2 i - 1) / 2. Rates in rad per
   --  time unit of mu; a and r_eq in one length unit; i in radians, [0, pi].
   --  Errors: Invalid_Input "a", "e", "i", "mu", "j2", "r_eq" (in this
   --  order); No_Value when a rate is not finite.

   function Sun_Synchronous_Inclination
     (A, E, Raan_Dot, Mu, J2, R_Eq : Real) return Result;
   --  i = acos (-raan_dot / K). Radians. Errors: Invalid_Input "a", "e",
   --  "raan_dot", "mu", "j2", "r_eq"; No_Value when K is zero or
   --  |raan_dot / K| > 1.

   function Nodal_Period (A, E, I, Mu, J2, R_Eq : Real) return Result;
   --  T = 2 pi / (mean_anomaly_dot + argp_dot), in time units of mu.
   --  Errors: those of J2_Rates; No_Value when the rate is not positive.

   function Apsidal_Period (A, E, I, Mu, J2, R_Eq : Real) return Result;
   --  T = 2 pi / |argp_dot|. Errors: those of J2_Rates; No_Value when the
   --  periapsis does not turn.

   function Sun_Synchronous_Semi_Major_Axis
     (E, I, Raan_Dot, Mu, J2, R_Eq : Real) return Result;
   --  a = (-3 sqrt (mu) J2 r_eq^2 cos i / (2 eta^4 raan_dot))^(2/7).
   --  Same length unit as r_eq. Errors: Invalid_Input "e", "i", "raan_dot",
   --  "mu", "j2", "r_eq"; No_Value when raan_dot is zero or no axis fits.

end Ricemath_Orbit.J2;
