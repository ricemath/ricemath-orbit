--  Equinoctial port; SPARK Off: float arithmetic/math are not proved.
with Ricemath_Orbit.Anomaly, Ricemath_Orbit.Types;
with Ricemath_Orbit.Classical, Ricemath_Orbit.Kepler;
generic
   type Real is digits <>;
   with package Ty is new Ricemath_Orbit.Types (Real);
   with package A is new Ricemath_Orbit.Anomaly (Real);
package Ricemath_Orbit.Equinoctial with SPARK_Mode => Off is
   subtype Result is A.Result;
   package K is new Ricemath_Orbit.Kepler (Real);
   package C is new Ricemath_Orbit.Classical (Real, Ty, K, A);
   subtype State_Result is C.State_Result;
   subtype Classical_Result is C.Classical_Result;
   type Equinoctial_Result (Ok : Boolean := True) is record
      case Ok is
         when True => Value : Ty.Equinoctial;
         when False => Err : Error;
      end case;
   end record;
   --  Units: p,r in L; v in L/t; mu in L^3/t^2; angles in radians.
   --  Other fields have no units. Invalid_Input checks follow field order:
   --  finite fields, p>0, classical e>=0 and i in [0,pi], then finite mu>0.
   --  Frame: fhat=[1-k*k+h*h,2*h*k,-2*k]/(1+h*h+k*k),
   --  ghat=[2*h*k,1+k*k-h*h,2*h]/(1+h*h+k*k).
   function Equinoctial_To_State
     (Elements : Ty.Equinoctial; Mu : Real) return State_Result;
   --  w=1+f cos l+g sin l; r=(p/w)(cos l fhat+sin l ghat);
   --  v=sqrt(mu/p)(-(g+sin l)fhat+(f+cos l)ghat). No_Value: w<=0 or overflow.
   function State_To_Equinoctial
     (State : Ty.State; Mu : Real) return Equinoctial_Result;
   --  hv=r x v; p=|hv|^2/mu; h=-hy/c; k=hx/c; c=|hv|+hz, or
   --  (hx^2+hy^2)/(|hv|-hz) for hz<0; f,g project eccentricity;
   --  l=atan2(r.ghat,r.fhat) in [0,2 pi). Invalid_Input also checks r!=0.
   --  No_Value: radial motion, inclination pi or overflow.
   function Classical_To_Equinoctial
     (Elements : Ty.Classical) return Equinoctial_Result;
   --  t=tan(i/2); lp=argp+raan; f=e cos lp; g=e sin lp; h=t cos raan;
   --  k=t sin raan; l=raan+argp+nu (turns kept); p stays. No_Value: overflow.
   function Equinoctial_To_Classical
     (Elements : Ty.Equinoctial) return Classical_Result;
   --  e=hypot(f,g); i=2 atan(hypot(h,k)); raan=atan2(k,h); lp=atan2(g,f);
   --  argp=lp-raan in [0,2 pi); nu=l-lp in (-pi,pi]; p stays.
   --  No_Value: nonfinite e. raan=0 for h=k=0; lp=0 for f=g=0.
   --  Longitudes: radians in [0,2 pi). Invalid_Input checks finite f,g,
   --  e=hypot(f,g)<1, then the finite input angle, in order.
   function Mean_Longitude_From_True
     (F, G, True_Longitude : Real) return Result;
   --  s=sqrt((1-e)(1+e)); F0=l+2 atan2(g cos l-f sin l,1+s+f cos l+g sin l);
   --  lambda=F0-f sin F0+g cos F0; l is wrapped true_longitude.
   function Eccentric_Longitude_From_Mean
     (F, G, Mean_Longitude : Real) return Result;
   --  Solve F0-f sin F0+g cos F0=lambda by safeguarded Newton.
   --  No_Convergence after 100 steps.
   function True_Longitude_From_Mean
     (F, G, Mean_Longitude : Real) return Result;
   --  lp=atan2(g,f); l=true_from_eccentric(F0-lp,e)+lp.
   --  Errors: those of Eccentric_Longitude_From_Mean and anomaly conversion.
end Ricemath_Orbit.Equinoctial;
