with Ricemath_Orbit.Types;
with Ricemath_Orbit.Lambert;
generic
   type Real is digits <>;
   with package Ty is new Ricemath_Orbit.Types (Real);
   with package L is new Ricemath_Orbit.Lambert (Real, Ty);
package Lambert_Checks is
   procedure Run (Root : String);
end Lambert_Checks;
