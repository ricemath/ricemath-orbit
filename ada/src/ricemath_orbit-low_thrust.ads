--  Low-thrust transfers, the Oberth effect and repeat ground tracks, the
--  port of src/low_thrust.rs. An error is a value, not an exception.
--  SPARK_Mode is Off: float arithmetic and math functions are not proved.
with Interfaces;

generic
   type Real is digits <>;
package Ricemath_Orbit.Low_Thrust with SPARK_Mode => Off is

   type Result (Ok : Boolean := True) is record
      case Ok is
         when True  => Value : Real := 0.0;
         when False => Err   : Ricemath_Orbit.Error;
      end case;
   end record;

   function Edelbaum_Delta_V (V0, Vf, Di : Real) return Result;
   --  hypot (v0 - vf, 2 sqrt (v0 vf) sin (pi di / 4)). Speeds above 0 in one
   --  unit, Di in rad, 0 to 2. Errors: Invalid_Input "v0", "vf", "di";
   --  No_Value if not finite.

   function Edelbaum_Start_Yaw (V0, Vf, Di : Real) return Result;
   --  The start yaw angle in rad, in [0, pi]. Same inputs and errors.

   function Constant_Acceleration_Time (Dv, A : Real) return Result;
   --  dv / a. Errors: Invalid_Input "dv" (at least 0), "a" (above 0).

   function Oberth_Excess_Speed (V_Inf, Dv, Rp, Mu : Real) return Result;
   --  The excess speed after a burn dv at periapsis. Errors: Invalid_Input
   --  "v_inf", "dv", "rp", "mu"; No_Value if the orbit stays bound.

   function Ground_Track_Shift (Period, Omega : Real) return Result;
   --  -omega period, in rad. Errors: Invalid_Input "period", "omega".

   function Repeat_Ground_Track_Semi_Major_Axis
     (Revs, Days : Interfaces.Unsigned_32; Omega, Mu : Real) return Result;
   --  The semi-major axis of a circular orbit that repeats its ground track
   --  after Revs orbits in Days rotations. Errors: Invalid_Input "revs",
   --  "days", "omega", "mu"; No_Value if not finite. No J2 term.

end Ricemath_Orbit.Low_Thrust;
