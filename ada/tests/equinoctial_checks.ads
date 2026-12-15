with Ricemath_Orbit.Types;
with Ricemath_Orbit.Equinoctial;
generic
   type Real is digits <>;
   with package Ty is new Ricemath_Orbit.Types (Real);
   with package Q is new Ricemath_Orbit.Equinoctial (Real, Ty, others => <>);
package Equinoctial_Checks is
   procedure Run (Root : String);
end Equinoctial_Checks;
