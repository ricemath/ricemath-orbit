--  Modified equinoctial elements and longitudes from src/equinoctial.rs.
--  SPARK_Mode is Off: float arithmetic and math functions are not proved.
with Ricemath_Orbit.Anomaly;
with Ricemath_Orbit.Types;
generic
   type Real is digits <>;
   with package Ty is new Ricemath_Orbit.Types (Real);
   with package A is new Ricemath_Orbit.Anomaly (Real);
package Ricemath_Orbit.Equinoctial with SPARK_Mode => Off is
   type Result (Ok : Boolean := True) is record
      case Ok is
         when True => Value : Real := 0.0;
         when False => Err : Ricemath_Orbit.Error;
      end case;
   end record;
   type State_Result (Ok : Boolean := True) is record
      case Ok is
         when True => Value : Ty.State;
         when False => Err : Ricemath_Orbit.Error;
      end case;
   end record;
   type Equinoctial_Result (Ok : Boolean := True) is record
      case Ok is
         when True => Value : Ty.Equinoctial;
         when False => Err : Ricemath_Orbit.Error;
      end case;
   end record;
   type Classical_Result (Ok : Boolean := True) is record
      case Ok is
         when True => Value : Ty.Classical;
         when False => Err : Ricemath_Orbit.Error;
      end case;
   end record;
   --  Frame: s2 = 1 + h*h + k*k; fhat = [1-k*k+h*h, 2*h*k, -2*k]/s2;
   --  ghat = [2*h*k, 1+k*k-h*h, 2*h]/s2. Both vectors are unitless.
   function Equinoctial_To_State
     (Elements : Ty.Equinoctial; Mu : Real) return State_Result;
   --  w = 1 + f cos l + g sin l; r = (p/w)(cos l fhat + sin l ghat),
   --  v = sqrt(mu/p)(-(g + sin l) fhat + (f + cos l) ghat).
   --  p and r in L, v in L/t, mu in L^3/t^2, l in rad; others unitless.
   --  Errors: Invalid_Input p (>0), f, g, h, k, l (finite), mu (>0),
   --  in order. No_Value for w <= 0 or a nonfinite result.
   function State_To_Equinoctial
     (State : Ty.State; Mu : Real) return Equinoctial_Result;
   --  hv = r x v, p = |hv|^2/mu, h = -hy/(|hv|+hz), k = hx/(|hv|+hz);
   --  f and g project the eccentricity vector; l = atan2(r.ghat, r.fhat).
   --  Units as above; l in [0, 2 pi). Errors: Invalid_Input r (finite,
   --  nonzero), v (finite), mu (>0), in order. No_Value for radial motion,
   --  inclination pi, or nonfinite output. The denominator avoids
   --  cancellation.
   function Classical_To_Equinoctial
     (Elements : Ty.Classical) return Equinoctial_Result;
   --  t = tan(i/2), lp = argp + raan; f = e cos lp, g = e sin lp,
   --  h = t cos raan, k = t sin raan, l = raan + argp + nu (turns kept).
   --  p in L, angles in rad; others unitless. Errors: Invalid_Input p (>0),
   --  e (>=0), i ([0, pi]), raan, argp, nu (finite), in order;
   --  No_Value for nonfinite output. Float pi is above the input limit.
   function Equinoctial_To_Classical
     (Elements : Ty.Equinoctial) return Classical_Result;
   --  e = hypot(f,g), i = 2 atan(hypot(h,k)), raan = atan2(k,h),
   --  lp = atan2(g,f), argp = lp - raan, nu = l - lp. Zero node and
   --  periapsis use zero angles. p in L; angles in rad, raan and argp in
   --  [0, 2 pi), nu in (-pi, pi]. Errors: Invalid_Input p (>0), f, g, h,
   --  k, l (finite), in order; No_Value for nonfinite e.
   function Mean_Longitude_From_True (F, G, True_Longitude : Real) return
        Result;
   --  Eccentric longitude F0 from l, then lambda = F0 - f sin F0 + g cos F0.
   --  Angles in rad, output in [0, 2 pi); f and g unitless. Errors:
   --  Invalid_Input f, g (finite), e = hypot(f,g) ([0,1)), true_longitude
   --  (finite), in order.
   function Eccentric_Longitude_From_Mean
     (F, G, Mean_Longitude : Real) return Result;
   --  Solve F0 - f sin F0 + g cos F0 = lambda by safeguarded Newton,
   --  at most 100 steps. Units and range as above. Errors: Invalid_Input
   --  f, g, e, mean_longitude in order; No_Convergence after 100 steps.
   function True_Longitude_From_Mean (F, G, Mean_Longitude : Real) return
        Result;
   --  lp = atan2(g,f); l = true_from_eccentric(F0-lp,e) + lp.
   --  Units and range as above. Errors: those of
   --  Eccentric_Longitude_From_Mean.
end Ricemath_Orbit.Equinoctial;
