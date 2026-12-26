with Ricemath_Orbit.Types;
with Ricemath_Orbit.Propagate;
with Ricemath_Orbit.Stumpff;
--  First-order covariance propagation, ported from the Rust module
--  covariance. The order of a state is x y z vx vy vz.
generic
   type Real is digits <>;
   with package Ty is new Ricemath_Orbit.Types (Real);
   with package Pr is new Ricemath_Orbit.Propagate (Real, Ty);
   with package St is new Ricemath_Orbit.Stumpff (Real);
package Ricemath_Orbit.Covariance with SPARK_Mode => Off is

   type Matrix6 is array (1 .. 6, 1 .. 6) of Real;

   type Matrix_Result (Ok : Boolean := True) is record
      case Ok is
         when True  => Value : Matrix6 := [others => [others => 0.0]];
         when False => Err   : Error;
      end case;
   end record;

   function State_Transition_Matrix
     (State : Ty.State; Dt, Mu : Real) return Matrix_Result;

   function Propagate_Covariance
     (State : Ty.State; Cov : Matrix6; Dt, Mu : Real) return Matrix_Result;

   function Propagate_Covariance_With_Noise
     (State : Ty.State; Cov, Noise : Matrix6; Dt, Mu : Real)
      return Matrix_Result;

end Ricemath_Orbit.Covariance;
