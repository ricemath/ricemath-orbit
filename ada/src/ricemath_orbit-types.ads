--  The input and result types (src/types.rs), generic over the float type.
--  SPARK_Mode is Off: the units with float arithmetic are not proved.
generic
   type Real is digits <>;
package Ricemath_Orbit.Types with SPARK_Mode => Off is

   type Vector is array (1 .. 3) of Real;

   type State is record
      R, V : Vector := (others => 0.0);
   end record;

   type Classical is record
      P, E, I, Raan, Argp, Nu : Real := 0.0;
   end record;

   type Equinoctial is record
      P, F, G, H, K, L : Real := 0.0;
   end record;

   type Direction is (Prograde, Retrograde);

   type Lambert is record
      V1, V2 : Vector := (others => 0.0);
   end record;

   type Hohmann is record
      Dv1, Dv2, Tof : Real := 0.0;
   end record;

   type Bi_Elliptic is record
      Dv1, Dv2, Dv3, Tof : Real := 0.0;
   end record;

   type J2_Rates is record
      Raan_Dot, Argp_Dot, Mean_Anomaly_Dot : Real := 0.0;
   end record;

end Ricemath_Orbit.Types;
