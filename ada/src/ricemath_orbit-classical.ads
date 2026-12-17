--  Conversions between a state and the classical elements, Delaunay
--  elements and conic point functions, the port of src/classical.rs.
--  An error is a value, not an exception.
--  SPARK_Mode is Off: float arithmetic and math functions are not proved.
with Ricemath_Orbit.Anomaly;
with Ricemath_Orbit.Kepler;
with Ricemath_Orbit.Types;

generic
   type Real is digits <>;
   with package Ty is new Ricemath_Orbit.Types (Real);
   with package K is new Ricemath_Orbit.Kepler (Real);
   with package A is new Ricemath_Orbit.Anomaly (Real);
package Ricemath_Orbit.Classical with SPARK_Mode => Off is

   type Delaunay is record
      Big_L, Big_G, Big_H, L, G, H : Real := 0.0;
   end record;
   --  Actions sqrt (mu a), sqrt (mu p), G cos (i); angles in radians.

   type Result (Ok : Boolean := True) is record
      case Ok is
         when True  => Value : Real := 0.0;
         when False => Err   : Ricemath_Orbit.Error;
      end case;
   end record;

   type State_Result (Ok : Boolean := True) is record
      case Ok is
         when True  => Value : Ty.State;
         when False => Err   : Ricemath_Orbit.Error;
      end case;
   end record;

   type Classical_Result (Ok : Boolean := True) is record
      case Ok is
         when True  => Value : Ty.Classical;
         when False => Err   : Ricemath_Orbit.Error;
      end case;
   end record;

   type Delaunay_Result (Ok : Boolean := True) is record
      case Ok is
         when True  => Value : Delaunay;
         when False => Err   : Ricemath_Orbit.Error;
      end case;
   end record;

   function Classical_To_State
     (Elements : Ty.Classical; Mu : Real) return State_Result;
   --  d = 1 + e cos nu, r = p / d, u = argp + nu; rhat and that from the
   --  rotation by raan, u, i; k = sqrt (mu / p); position r rhat; velocity
   --  (k e sin nu) rhat + (k d) that. p in L, angles in rad, mu in L^3/t^2.
   --  Errors: Invalid_Input "p", "e", "i" (in [0, pi]), "raan", "argp",
   --  "nu", "mu", in this order; No_Value when d <= 0, when e >= 1 and
   --  |nu| >= pi, or when a result is not finite.

   function State_To_Classical
     (State : Ty.State; Mu : Real) return Classical_Result;
   --  h = r x v, p = |h|^2 / mu, i = atan2 (hypot (hx, hy), hz), node and
   --  eccentricity vector from h; raan, argp in [0, 2 pi), nu in (-pi, pi].
   --  Errors: Invalid_Input "r" (not finite or zero), "v", "mu", in this
   --  order; No_Value for h = 0 or a result that is not finite.

   function Classical_To_Delaunay
     (Elements : Ty.Classical; Mu : Real) return Delaunay_Result;
   --  G = sqrt (mu) sqrt (p), L = G / sqrt ((1 - e) (1 + e)), H = G cos i,
   --  l = mean anomaly of nu (turns kept), g = argp, h = raan.
   --  Errors: Invalid_Input "p", "e" (0 <= e < 1), "i", "raan", "argp",
   --  "nu", "mu", in this order; No_Value on overflow.

   function Delaunay_To_Classical
     (D : Delaunay; Mu : Real) return Classical_Result;
   --  e = sqrt ((L - G) / L) sqrt (1 + G / L), p = (G / sqrt mu)^2,
   --  i = atan2 (sine, H / G). Errors: Invalid_Input "big_l", "big_g",
   --  "big_h", "l", "g", "h", "mu", in this order; No_Value for an
   --  unrepresentable ellipse; the error of Kepler's equation.

   function Flight_Path_Angle (E, Nu : Real) return Result;
   --  atan2 (e sin nu, 1 + e cos nu) in rad. Errors: Invalid_Input "e",
   --  "nu"; No_Value at or beyond an asymptote.

   function Radius_At_True (P, E, Nu : Real) return Result;
   --  p / (1 + e cos nu), in the unit of p. Errors: Invalid_Input "p",
   --  "e", "nu"; No_Value at or beyond an asymptote.

   function Speed_At_True (P, E, Nu, Mu : Real) return Result;
   --  sqrt (mu / p) hypot (1 + e cos nu, e sin nu), in L / t.
   --  Errors: Invalid_Input "p", "e", "nu", "mu"; No_Value as above.

   function True_At_Radius (P, E, R : Real) return Result;
   --  acos ((p / r - 1) / e) in [0, pi]. Errors: Invalid_Input "p", "e",
   --  "r"; No_Value for a circle or a radius not reachable.

end Ricemath_Orbit.Classical;
