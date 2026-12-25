with Ricemath_Orbit.Types;
--  Circular restricted three-body functions, ported from the Rust module
--  three_body. The normalized system has the two bodies at distance 1,
--  total mass 1 and angular rate 1. M is the mass ratio of the smaller body.
generic
   type Real is digits <>;
   with package Ty is new Ricemath_Orbit.Types (Real);
package Ricemath_Orbit.Three_Body with SPARK_Mode => Off is

   type Result (Ok : Boolean := True) is record
      case Ok is
         when True  => Value : Real := 0.0;
         when False => Err   : Error;
      end case;
   end record;

   type Vector_Result (Ok : Boolean := True) is record
      case Ok is
         when True  => Value : Ty.Vector := [others => 0.0];
         when False => Err   : Error;
      end case;
   end record;

   type State_Result (Ok : Boolean := True) is record
      case Ok is
         when True  => Value : Ty.State;
         when False => Err   : Error;
      end case;
   end record;

   type Points is record
      L1, L2, L3, L4, L5 : Ty.Vector := [others => 0.0];
   end record;

   type Points_Result (Ok : Boolean := True) is record
      case Ok is
         when True  => Value : Points;
         when False => Err   : Error;
      end case;
   end record;

   function Cr3bp_Mass_Ratio (M1, M2 : Real) return Result;

   function Cr3bp_Acceleration
     (R, V : Ty.Vector; M : Real) return Vector_Result;

   function Jacobi_Constant (R, V : Ty.Vector; M : Real) return Result;

   function Lagrange_Points (M : Real) return Points_Result;

   function Cr3bp_Angular_Rate (Mu_Total, A : Real) return Result;

   function Cr3bp_To_Si (State : Ty.State; A, N : Real) return State_Result;

   function Cr3bp_From_Si (State : Ty.State; A, N : Real) return State_Result;

   function Cr3bp_Time_To_Si (T, N : Real) return Result;

   function Cr3bp_Time_From_Si (T, N : Real) return Result;

end Ricemath_Orbit.Three_Body;
