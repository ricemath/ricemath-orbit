--  Replay of the functions of src/stumpff.rs and src/classical.rs in one
--  float type (test code). src/vector.rs has no fixture rows.
with Ricemath_Orbit.Classical;
with Ricemath_Orbit.Stumpff;
with Ricemath_Orbit.Types;

generic
   type Real is digits <>;
   with package Ty is new Ricemath_Orbit.Types (Real);
   with package S is new Ricemath_Orbit.Stumpff (Real);
   with package C is new Ricemath_Orbit.Classical (Real, Ty, others => <>);
package Part5_Replay is
   function Run_All (Values : String) return Natural;
   --  The number of failed fixture rows of stumpff_c2, stumpff_c3,
   --  classical_to_state and state_to_classical in the file Values.
end Part5_Replay;
