--  Orbit transfers and plane changes, the port of src/maneuver.rs.
--  An error is a value, not an exception.
--  SPARK_Mode is Off: float arithmetic and math functions are not proved.
with Interfaces;
with Ricemath_Orbit.Types;

generic
   type Real is digits <>;
   with package Ty is new Ricemath_Orbit.Types (Real);
package Ricemath_Orbit.Maneuver with SPARK_Mode => Off is

   type Result (Ok : Boolean := True) is record
      case Ok is
         when True  => Value : Real := 0.0;
         when False => Err   : Ricemath_Orbit.Error;
      end case;
   end record;

   type Hohmann_Result (Ok : Boolean := True) is record
      case Ok is
         when True  => Transfer : Ty.Hohmann;
         when False => Err      : Ricemath_Orbit.Error;
      end case;
   end record;

   type Bi_Elliptic_Result (Ok : Boolean := True) is record
      case Ok is
         when True  => Transfer : Ty.Bi_Elliptic;
         when False => Err      : Ricemath_Orbit.Error;
      end case;
   end record;

   function Hohmann (R1, R2, Mu : Real) return Hohmann_Result;
   --  Two burns between coplanar circular orbits of radii r1, r2.
   --  dv1 = sqrt (mu / r1) d / (q_to + 1), d = (r2 - r1) / (r1 + r2),
   --  dv2 = sqrt (mu / r2) d / (1 + q_from); tof = pi a sqrt (a / mu),
   --  a = (r1 + r2) / 2. Speeds in sqrt (mu / r), time in the unit of mu.
   --  Errors: Invalid_Input "r1", "r2", "mu"; No_Value if not finite.

   function Bielliptic (R1, Rb, R2, Mu : Real) return Bi_Elliptic_Result;
   --  Three burns through the apoapsis radius rb. Same units as Hohmann.
   --  Errors: Invalid_Input "r1", "rb", "r2", "mu", and "rb" when rb is
   --  below max (r1, r2); No_Value if a value is not finite.

   function Plane_Change (V, Angle : Real) return Result;
   --  dv = 2 v sin (angle / 2). Angle in radians, [0, pi]; v >= 0.
   --  Errors: Invalid_Input "v", "angle"; No_Value if not finite.

   function Combined_Plane_Change (V1, V2, Angle : Real) return Result;
   --  dv = hypot (v1 - v2, 2 sqrt (v1 v2) sin (angle / 2)). Radians.
   --  Errors: Invalid_Input "v1", "v2", "angle"; No_Value if not finite.

   function Departure_Delta_V (R, V_Inf, Mu : Real) return Result;
   --  Delta v to leave a circular orbit of radius r on a hyperbola with
   --  excess speed v_inf (Oberth form, no cancellation at small v_inf).
   --  Errors: Invalid_Input "r", "v_inf", "mu"; No_Value if not finite.

   function Phasing
     (R, Phase : Real; Revs : Interfaces.Unsigned_32; Mu : Real)
      return Hohmann_Result;
   --  Two equal burns that change the phase by Phase radians in Revs turns
   --  of a circular orbit of radius r: gap = expm1 (-2/3 ln1p (fraction)),
   --  fraction = -phase / (2 pi revs); dv = v gap / (sqrt (1 - gap) + 1).
   --  Errors: Invalid_Input "r", "phase", "revs", "mu"; No_Value.

   function Rendezvous_Phase_Angle (R1, R2, Mu : Real) return Result;
   --  Lead angle of the target for a Hohmann transfer from r1 to r2:
   --  -pi expm1 (3/2 ln1p ((r1 - r2) / (2 r2))). Radians.
   --  Errors: Invalid_Input "r1", "r2", "mu"; No_Value if not finite.

end Ricemath_Orbit.Maneuver;
