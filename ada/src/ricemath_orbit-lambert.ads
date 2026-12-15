--  Universal-variable transfers. SPARK is Off: float math is not proved.
with Interfaces;
with Ricemath_Orbit.Types, Ricemath_Orbit.Stumpff;
generic
   type Real is digits <>;
   with package Ty is new Ricemath_Orbit.Types (Real);
package Ricemath_Orbit.Lambert with SPARK_Mode => Off is
   package S is new Ricemath_Orbit.Stumpff (Real);
   subtype Result is S.Result;
   subtype Revolution_Count is Interfaces.Unsigned_32;
   type Lambert_Result (Ok : Boolean := True) is record
      case Ok is
         when True => Value : Ty.Lambert;
         when False => Err : Ricemath_Orbit.Error;
      end case;
   end record;
   type Minimum_Result (Ok : Boolean := True) is record
      case Ok is
         when True => Axis, Time : Real := 0.0;
         when False => Err : Ricemath_Orbit.Error;
      end case;
   end record;
   --  t=(chi^3 c3+A sqrt(y))/sqrt(mu), v1=(r2-f r1)/g, v2=(gdot r2-r1)/g.
   --  Positions: L; tof: t; mu: L^3/t^2; velocities: L/t. Direction sets h_z.
   --  Errors in order: Invalid_Input r1, r2, tof, mu; No_Value for collinear
   --  inputs, overflow or bracket failure; No_Convergence after 300 steps.
   function Lambert
     (R1, R2 : Ty.Vector; Tof, Mu : Real; Direction : Ty.Direction)
      return Lambert_Result;
   --  Same equation, units and errors; solve between 4 pi^2 N^2 and
   --  4 pi^2 (N+1)^2. No_Value for an unresolved interval or time below its
   --  minimum. Revs=0 gives Lambert. Right_Branch selects the upper root.
   function Lambert_Multi
     (R1, R2 : Ty.Vector; Tof, Mu : Real; Direction : Ty.Direction;
      Revs : Revolution_Count; Right_Branch : Boolean) return Lambert_Result;
   --  a_m=s/2; t_m=a_m sqrt(a_m/mu) (delta+sin(delta)), delta=2 atan2(sqrt(c),
   --  sqrt(s-c)); long factor: 2 pi-delta-sin(delta). Axis: L; time: t.
   --  Errors: Invalid_Input r1, r2, mu in order; No_Value for collinearity
   --  or overflow. Positions: L; mu: L^3/t^2.
   function Lambert_Min_Energy
     (R1, R2 : Ty.Vector; Mu : Real; Direction : Ty.Direction)
      return Minimum_Result;
   --  sqrt(2) (s^(3/2)-/+(s-c)^(3/2))/(3 sqrt(mu)), in t.
   --  Factor the short difference of cubes. Units and errors as above.
   function Lambert_Parabolic_Time
     (R1, R2 : Ty.Vector; Mu : Real; Direction : Ty.Direction) return Result;
end Ricemath_Orbit.Lambert;
