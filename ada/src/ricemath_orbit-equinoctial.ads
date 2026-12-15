--  Modified equinoctial elements and longitudes from src/equinoctial.rs.
--  SPARK_Mode is Off: float arithmetic and math functions are not proved.
with Ricemath_Orbit.Anomaly;
with Ricemath_Orbit.Types;
generic
   type Real is digits <>;
   with package Ty is new Ricemath_Orbit.Types (Real);
   with package A is new Ricemath_Orbit.Anomaly (Real);
package Ricemath_Orbit.Equinoctial with SPARK_Mode => Off is
   subtype Result is A.Result;
   type State_Result (Ok : Boolean := True) is record
      case Ok is
         when True => Value : Ty.State;
         when False => Err : Error;
      end case;
   end record;
   type Equinoctial_Result (Ok : Boolean := True) is record
      case Ok is
         when True => Value : Ty.Equinoctial;
         when False => Err : Error;
      end case;
   end record;
   type Classical_Result (Ok : Boolean := True) is record
      case Ok is
         when True => Value : Ty.Classical;
         when False => Err : Error;
      end case;
   end record;
   --  Units: p, r in L; v in L/t; mu in L^3/t^2; angles in rad.
   --  Other fields are unitless. Invalid_Input checks follow field order.
   --  s2=1+h*h+k*k; fhat=[1-k*k+h*h,2*h*k,-2*k]/s2;
   --  ghat=[2*h*k,1+k*k-h*h,2*h]/s2; w=1+f cos l+g sin l.
   function Equinoctial_To_State
     (Elements : Ty.Equinoctial; Mu : Real) return State_Result;
   --  r=(p/w)(cos l fhat+sin l ghat);
   --  v=sqrt(mu/p)(-(g+sin l)fhat+(f+cos l)ghat).
   --  Errors: p>0; finite f,g,h,k,l; mu>0. No_Value: w<=0 or overflow.
   function State_To_Equinoctial
     (State : Ty.State; Mu : Real) return Equinoctial_Result;
   --  hv=r x v; p=|hv|^2/mu; h=-hy/(|hv|+hz); k=hx/(|hv|+hz).
   --  f,g project eccentricity; l=atan2(r.ghat,r.fhat) in [0,2 pi).
   --  Errors: finite nonzero r, finite v, mu>0; No_Value: radial,
   --  inclination pi, or overflow. The denominator avoids cancellation.
   function Classical_To_Equinoctial
     (Elements : Ty.Classical) return Equinoctial_Result;
   --  t=tan(i/2); lp=argp+raan; f=e cos lp; g=e sin lp;
   --  h=t cos raan; k=t sin raan; l=raan+argp+nu (turns kept).
   --  Errors: p>0, e>=0, i in [0,pi], finite raan,argp,nu; overflow.
   function Equinoctial_To_Classical
     (Elements : Ty.Equinoctial) return Classical_Result;
   --  e=hypot(f,g); i=2 atan(hypot(h,k)); raan=atan2(k,h);
   --  lp=atan2(g,f); argp=lp-raan in [0,2 pi); nu=l-lp in (-pi,pi].
   --  Zero node/periapsis use zero. Errors: p>0, finite f,g,h,k,l;
   --  No_Value for nonfinite e.
   function Mean_Longitude_From_True
     (F, G, True_Longitude : Real) return Result;
   --  Eccentric longitude F0 from l; lambda=F0-f sin F0+g cos F0.
   --  Longitudes in [0,2 pi). Errors: finite f,g; hypot(f,g)<1;
   --  finite true_longitude, in order. f,g are unitless.
   function Eccentric_Longitude_From_Mean
     (F, G, Mean_Longitude : Real) return Result;
   --  Solve F0-f sin F0+g cos F0=lambda by safeguarded Newton.
   --  Units/range as above. Errors: finite f,g; hypot(f,g)<1;
   --  finite mean_longitude; No_Convergence after 100 steps.
   function True_Longitude_From_Mean
     (F, G, Mean_Longitude : Real) return Result;
   --  lp=atan2(g,f); l=true_from_eccentric(F0-lp,e)+lp.
   --  Units, range and errors as Eccentric_Longitude_From_Mean.
end Ricemath_Orbit.Equinoctial;
