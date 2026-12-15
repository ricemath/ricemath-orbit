--  Replay of the functions of src/j2.rs, src/kepler.rs and src/maneuver.rs
--  in one float type (test code).
with Ricemath_Orbit.J2;
with Ricemath_Orbit.Kepler;
with Ricemath_Orbit.Maneuver;
with Ricemath_Orbit.Types;

generic
   type Real is digits <>;
   with package Ty is new Ricemath_Orbit.Types (Real);
   with package J is new Ricemath_Orbit.J2 (Real, Ty);
   with package K is new Ricemath_Orbit.Kepler (Real);
   with package M is new Ricemath_Orbit.Maneuver (Real, Ty);
package Orbit_Replay is
   function Run_All (Values, Data_Dir, Suffix : String) return Natural;
   --  The number of failed fixture rows. Values is the file with a header
   --  (values.tsv or values_f32.tsv). Data_Dir ends in "/" and holds the
   --  files j2_periods, time_of_flight and phasing; Suffix is "" or "_f32".
end Orbit_Replay;
