--  Relative motion near a target on a circular orbit (Clohessy-Wiltshire),
--  the port of src/relative.rs. Frame: x radial outward, y along the track,
--  z normal to the orbit. State order x, y, z, vx, vy, vz.
--  An error is a value, not an exception.
--  SPARK_Mode is Off: float arithmetic and math functions are not proved.
with Ricemath_Orbit.Types;

generic
   type Real is digits <>;
   with package Ty is new Ricemath_Orbit.Types (Real);
package Ricemath_Orbit.Relative with SPARK_Mode => Off is

   type Matrix6 is array (1 .. 6, 1 .. 6) of Real;

   type Two_Impulse is record
      Dv1, Dv2 : Ty.Vector := [others => 0.0];
   end record;

   type Result (Ok : Boolean := True) is record
      case Ok is
         when True  => Value : Real := 0.0;
         when False => Err   : Ricemath_Orbit.Error;
      end case;
   end record;

   type Matrix_Result (Ok : Boolean := True) is record
      case Ok is
         when True  => Value : Matrix6 := [others => [others => 0.0]];
         when False => Err   : Ricemath_Orbit.Error;
      end case;
   end record;

   type State_Result (Ok : Boolean := True) is record
      case Ok is
         when True  => Value : Ty.State;
         when False => Err   : Ricemath_Orbit.Error;
      end case;
   end record;

   type Two_Impulse_Result (Ok : Boolean := True) is record
      case Ok is
         when True  => Value : Two_Impulse;
         when False => Err   : Ricemath_Orbit.Error;
      end case;
   end record;

   function Cw_State_Transition (N, T : Real) return Matrix_Result;
   --  The 6 by 6 transition matrix for the time T (s). N is the mean motion
   --  of the target in rad/s. Errors: Invalid_Input "n", "t"; No_Value if
   --  an entry is not finite.

   function Cw_Propagate
     (R0, V0 : Ty.Vector; N, T : Real) return State_Result;
   --  The relative state after T. Errors: Invalid_Input "n", "t", "r0",
   --  "v0"; No_Value if a result is not finite.

   function Cw_Two_Impulse
     (R0, V0 : Ty.Vector; N, Tof : Real) return Two_Impulse_Result;
   --  The two burns to reach the origin at rest after Tof. Errors:
   --  Invalid_Input "n", "tof", "r0", "v0"; No_Value for a singular
   --  position block (n tof near k pi) or a result that is not finite.

   function Hill_Drift_Per_Orbit (Da : Real) return Result;
   --  -3 pi da. Errors: Invalid_Input "da"; No_Value if not finite.

   function Hill_Drift_Rate (N, Da : Real) return Result;
   --  -(3/2) n da. Errors: Invalid_Input "n", "da"; No_Value if not finite.

end Ricemath_Orbit.Relative;
