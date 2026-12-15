--  Universal and secular propagation, the port of src/propagate.rs.
--  SPARK_Mode is Off: float arithmetic and math functions are not proved.
with Ricemath_Orbit.Types;
generic
   type Real is digits <>;
   with package Ty is new Ricemath_Orbit.Types (Real);
package Ricemath_Orbit.Propagate with SPARK_Mode => Off is
   type Result (Ok : Boolean := True) is record
      case Ok is
         when True => Value : Real := 0.0;
         when False => Err : Error;
      end case;
   end record;
   type State_Result (Ok : Boolean := True) is record
      case Ok is
         when True => Value : Ty.State;
         when False => Err : Error;
      end case;
   end record;
   type Classical_Result (Ok : Boolean := True) is record
      case Ok is
         when True => Value : Ty.Classical;
         when False => Err : Error;
      end case;
   end record;
   function Universal_Anomaly (R0, Rv0, Alpha, Dt, Mu : Real) return Result;
   --  Solve (rv0/sqrt(mu)) chi^2 c2 + (1-alpha r0) chi^3 c3 + r0 chi
   --  = sqrt(mu) dt, psi=alpha chi^2. Units: chi sqrt(L), r0 L,
   --  rv0 L^2/t, alpha 1/L, dt t, mu L^3/t^2. Zero dt returns zero.
   --  Errors: Invalid_Input r0, rv0, alpha, dt, mu in order; No_Value for
   --  overflow or bracket failure; No_Convergence after 200 Newton steps.
   function Propagate (State : Ty.State; Dt, Mu : Real) return State_Result;
   --  r1=f r+g v, v1=fdot r+gdot v; f=1-chi^2 c2/r0,
   --  g=chi (r0 (1-psi c3)+(rv0/sqrt(mu)) chi c2)/sqrt(mu),
   --  fdot=sqrt(mu) chi (psi c3-1)/(r0 |r1|), gdot=1-chi^2 c2/|r1|.
   --  Position: L; velocity: L/t; dt: t; mu: L^3/t^2. Zero dt keeps bits.
   --  Errors: Invalid_Input r (finite, nonzero), v, dt, mu in order;
   --  No_Value for nonfinite results or zero radius; solver errors pass on.
   function Propagate_J2_Secular
     (Elements : Ty.Classical; Dt, Mu, J2, R_Eq : Real)
      return Classical_Result;
   --  Advance node, periapsis and mean anomaly by angle1=angle+rate dt;
   --  convert the advanced mean anomaly to true anomaly. Keep p, e, i.
   --  p and r_eq: L; dt: t; mu: L^3/t^2; angles: rad; J2: dimensionless.
   --  Errors: Invalid_Input p,e,i,raan,argp,nu,dt,mu,j2,r_eq in order;
   --  No_Value for nonfinite axes, rates or angles; Kepler solver errors.
end Ricemath_Orbit.Propagate;
