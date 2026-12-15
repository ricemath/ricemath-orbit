--  Equinoctial port; SPARK Off: float arithmetic/math are not proved.
with Ricemath_Orbit.Anomaly, Ricemath_Orbit.Types;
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
   --  Units: p,r in L; v in L/t; mu in L^3/t^2; angles in rad;
   --  Other fields are dimensionless. All angles and longitudes are radians.
   --  Invalid_Input checks follow field order, then mu if present.
   --  Frame: fhat=[1-k*k+h*h,2*h*k,-2*k]/(1+h*h+k*k),
   --  ghat=[2*h*k,1+k*k-h*h,2*h]/(1+h*h+k*k).
   function Equinoctial_To_State
     (Elements : Ty.Equinoctial; Mu : Real) return State_Result;
   --  w=1+f cos l+g sin l; r=(p/w)(cos l fhat+sin l ghat);
   --  v=sqrt(mu/p)(-(g+sin l)fhat+(f+cos l)ghat), in L/t.
   --  Invalid_Input: finite p>0, finite f,g,h,k,l, finite mu>0.
   --  No_Value: w<=0 or a nonfinite output. Position is in L.
   function State_To_Equinoctial
     (State : Ty.State; Mu : Real) return Equinoctial_Result;
   --  hv=r x v; p=|hv|^2/mu in L; h=-hy/c; k=hx/c; c=|hv|+hz.
   --  For hz<0 use c=(hx^2+hy^2)/(|hv|-hz) to avoid cancellation.
   --  f,g project eccentricity; l=atan2(r.ghat,r.fhat) in [0,2 pi).
   --  Invalid_Input: finite nonzero r in L, finite v in L/t, finite
   --  mu>0 in L^3/t^2. No_Value for radial
   --  motion, inclination pi, or overflow.
   function Classical_To_Equinoctial
     (Elements : Ty.Classical) return Equinoctial_Result;
   --  t=tan(i/2); lp=argp+raan; f=e cos lp; g=e sin lp;
   --  h=t cos raan; k=t sin raan; l=raan+argp+nu (turns kept).
   --  p stays in L. Invalid_Input: finite p>0, finite e>=0, finite
   --  i in [0,pi], finite raan,argp,nu. No_Value for overflow.
   --  Float pi exceeds the f64 range bound and is rejected.
   function Equinoctial_To_Classical
     (Elements : Ty.Equinoctial) return Classical_Result;
   --  e=hypot(f,g); i=2 atan(hypot(h,k)); raan=atan2(k,h);
   --  lp=atan2(g,f); argp=lp-raan in [0,2 pi); nu=l-lp in (-pi,pi].
   --  p stays in L. Invalid_Input: finite p>0 and finite f,g,h,k,l.
   --  No_Value for nonfinite e; raan=0 for h=k=0 and lp=0 for f=g=0.
   function Mean_Longitude_From_True
     (F, G, True_Longitude : Real) return Result;
   --  s=sqrt((1-e)(1+e)), e=hypot(f,g), l=wrapped true longitude.
   --  F0=l+2 atan2(g cos l-f sin l,1+s+f cos l+g sin l).
   --  Mean longitude lambda=F0-f sin F0+g cos F0, in radians.
   --  Range [0,2 pi). Invalid_Input checks f, g, e=hypot(f,g),
   --  true_longitude in that order: finite values with e<1.
   function Eccentric_Longitude_From_Mean
     (F, G, Mean_Longitude : Real) return Result;
   --  Solve F0-f sin F0+g cos F0=lambda by safeguarded Newton.
   --  Output in radians in [0,2 pi). Invalid_Input checks f, g, e,
   --  mean_longitude in order, as above. No_Convergence after 100 steps.
   function True_Longitude_From_Mean
     (F, G, Mean_Longitude : Real) return Result;
   --  lp=atan2(g,f); l=true_from_eccentric(F0-lp,e)+lp.
   --  Output in radians. Range and errors as Eccentric_Longitude_From_Mean.
end Ricemath_Orbit.Equinoctial;
