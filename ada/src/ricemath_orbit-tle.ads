--  Native port of src/tle.rs; file units and validation order are retained.
package Ricemath_Orbit.Tle with SPARK_Mode => Off is
   type Element_Set is record
      Satnum : Natural := 0;
      Classification : Character := ' ';
      Designator : String (1 .. 8) := [others => ' '];
      Epoch_Year : Natural := 0;
      Epoch_Day, Ndot, Nddot, Bstar : Long_Float := 0.0;
      Ephemeris_Type, Element_Number : Natural := 0;
      Inclination, Raan, Eccentricity, Arg_Perigee : Long_Float := 0.0;
      Mean_Anomaly, Mean_Motion : Long_Float := 0.0;
      Rev_Number : Natural := 0;
   end record;
   type Tle_Result (Ok : Boolean := True) is record
      case Ok is
         when True => Value : Element_Set;
         when False => Err : Error;
      end case;
   end record;
   --  Sum digits and minus signs modulo ten; exclude the stored digit.
   function Tle_Checksum (Line : String) return Natural;
   --  69 ASCII characters per line, optional trailing CR/LF; first bad field
   --  gives Invalid_Input. Degrees, rev/day, inverse Earth radii; no
        propagation.
   function Parse_Tle (Line1, Line2 : String) return Tle_Result;
end Ricemath_Orbit.Tle;
