--  Helpers for 3-vectors, the port of src/vector.rs.
--  The operations keep the Rust order: no fused operations.
--  SPARK_Mode is Off: float arithmetic is not proved.
with Ricemath_Orbit.Types;

generic
   type Real is digits <>;
   with package Ty is new Ricemath_Orbit.Types (Real);
package Ricemath_Orbit.Vector with SPARK_Mode => Off is

   subtype Vec is Ty.Vector;

   function Add (A, B : Vec) return Vec;
   --  The sum a + b, part by part. Same unit and frame for both inputs.
   --  No range check: NaN and infinite parts follow the float rules.

   function Sub (A, B : Vec) return Vec;
   --  The difference a - b, part by part. Same unit and frame.

   function Scale (S : Real; A : Vec) return Vec;
   --  The product s a. The unit is the unit of s times the unit of a.

   function Dot (A, B : Vec) return Real;
   --  ax bx + ay by + az bz, summed in this order. Unit: product of units.

   function Cross (A, B : Vec) return Vec;
   --  The vector product a x b. Unit: product of units.

   function Norm (A : Vec) return Real;
   --  sqrt (ax^2 + ay^2 + az^2), scaled by the largest absolute part m:
   --  m sqrt ((ax/m)^2 + (ay/m)^2 + (az/m)^2); 0 when m is 0; NaN when a
   --  part is NaN; infinite when a part is infinite. Unit: unit of the parts.

end Ricemath_Orbit.Vector;
