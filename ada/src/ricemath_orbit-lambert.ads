--  Universal-variable transfers, the port of src/lambert.rs.
--  SPARK_Mode is Off: float arithmetic and math functions are not proved.
with Interfaces;
with Ricemath_Orbit.Types;
generic
   type Real is digits <>;
   with package Ty is new Ricemath_Orbit.Types (Real);
package Ricemath_Orbit.Lambert with SPARK_Mode => Off is
   subtype Revolution_Count is Interfaces.Unsigned_32;
   type Result (Ok : Boolean := True) is record
      case Ok is
         when True  => Value : Real := 0.0;
         when False => Err : Ricemath_Orbit.Error;
      end case;
   end record;
   type Lambert_Result (Ok : Boolean := True) is record
      case Ok is
         when True  => Value : Ty.Lambert;
         when False => Err : Ricemath_Orbit.Error;
      end case;
   end record;
   type Minimum_Result (Ok : Boolean := True) is record
      case Ok is
         when True  => Axis, Time : Real := 0.0;
         when False => Err : Ricemath_Orbit.Error;
      end case;
   end record;
   function Lambert
     (R1, R2 : Ty.Vector; Tof, Mu : Real; Direction : Ty.Direction)
      return Lambert_Result;
   --  Solve t = (chi^3 c3 + A sqrt(y))/sqrt(mu), then v1 = (r2-f r1)/g,
   --  v2 = (gdot r2-r1)/g. Positions in L, time in t, mu in L^3/t^2;
   --  velocities in L/t. No complete revolution. Direction selects h_z.
   --  Errors: Invalid_Input r1, r2, tof, mu, in order; No_Value for
   --  collinearity, overflow or bracket failure; No_Convergence at 300 steps.
   function Lambert_Multi
     (R1, R2 : Ty.Vector; Tof, Mu : Real; Direction : Ty.Direction;
      Revs : Revolution_Count; Right_Branch : Boolean) return Lambert_Result;
   --  The same equation on either side of its minimum between
   --  4 pi^2 N^2 and 4 pi^2 (N+1)^2. Units and input errors as Lambert.
   --  No_Value also for an unresolved interval or time below the minimum.
   --  No_Convergence at 300 steps. Revs = 0 calls Lambert.
   function Lambert_Min_Energy
     (R1, R2 : Ty.Vector; Mu : Real; Direction : Ty.Direction)
      return Minimum_Result;
   --  a_m = s/2; t_m = a_m sqrt(a_m/mu) (delta + sin(delta)) for the
   --  short direction, with delta = 2 atan2(sqrt(c), sqrt(s-c)).
   --  The long factor is 2 pi - delta - sin(delta). Axis in L, time in t.
   --  Errors: Invalid_Input r1, r2, mu, in order; No_Value for collinearity
   --  or a result outside the type. Positions in L, mu in L^3/t^2.
   function Lambert_Parabolic_Time
     (R1, R2 : Ty.Vector; Mu : Real; Direction : Ty.Direction) return Result;
   --  sqrt(2) (s^(3/2) -/+ (s-c)^(3/2)) / (3 sqrt(mu)), in t.
   --  Factor the short difference of cubes. Units and errors as above.
end Ricemath_Orbit.Lambert;
