with Ricemath_Orbit.Types, Ricemath_Orbit.Equinoctial;
generic type Real is digits <>; with package Ty is new Ricemath_Orbit.Types (Real);
   with package Q is new Ricemath_Orbit.Equinoctial (Real, Ty, others => <>);
package Equinoctial_Checks is
   type Reals is array (Positive range <>) of Real; function Values (E : Ty.Equinoctial) return Reals;
   function Values (S : Ty.State) return Reals;
   function Sample (N : Real) return Ty.State;
   procedure Run (Root : String); end Equinoctial_Checks;
