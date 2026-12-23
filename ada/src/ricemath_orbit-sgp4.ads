--  Native port of src/sgp4.rs: near-Earth SGP4 (Spacetrack Report 3 section 6,
--  AIAA 2006-6753 safeguards). Periods of 225 minutes or more are refused.
--  Output is TEME of date in km and km/s; time is minutes from the TLE epoch.
with Ricemath_Orbit.Tle;
package Ricemath_Orbit.Sgp4 with SPARK_Mode => Off is
   type Gravity_Constants is (Wgs72, Wgs84);
   --  Wgs72 is the model of the published cases.

   type Sgp4_Kind is
     (Eccentricity_Out_Of_Range, Negative_Mean_Motion, Decayed_Satellite,
      Deep_Space_Not_Supported, Invalid_Input_Value, No_Convergence_Kind);
   --  One kind for each variant of the Rust Sgp4Error enum.

   type Vector is array (1 .. 3) of Long_Float;
   type State is record
      R, V : Vector := [others => 0.0];
   end record;
   --  R in km, V in km/s, TEME of date.

   type Model is private;

   type Init_Result (Ok : Boolean := True) is record
      case Ok is
         when True => Value : Model;
         when False => Err : Sgp4_Kind;
      end case;
   end record;
   type State_Result (Ok : Boolean := True) is record
      case Ok is
         when True => Value : State;
         when False => Err : Sgp4_Kind;
      end case;
   end record;

   function Display (K : Sgp4_Kind) return String;
   --  The Rust Display text of the error kind.

   function Sgp4_Init
     (Tle : Ricemath_Orbit.Tle.Element_Set;
      Constants : Gravity_Constants := Wgs72) return Init_Result;
   --  Angles in degrees, mean motion in rev/day, as in the TLE. Errors: bad
   --  eccentricity, mean motion, angle or drag term; period >= 225 minutes.

   function Sgp4_Propagate (M : Model; Minutes : Long_Float) return
      State_Result;
   --  Minutes from epoch, positive, negative or zero; no model is changed.
   --  Errors: nonfinite time, decay, bad eccentricity, Kepler no convergence.
private
   type Model is record
      Radius, J2, J3, J4, Xke : Long_Float := 0.0;
      A, N, E, I, Node, Arg, Mean, Bstar : Long_Float := 0.0;
      C1, C4, C5, D_Arg, D_Mean, Eta, D2, D3, D4, T3, T4, T5 : Long_Float :=
         0.0;
      Simple : Boolean := True;
      R_Mean, R_Arg, R_Node, R_Node_Drag : Long_Float := 0.0;
   end record;
end Ricemath_Orbit.Sgp4;
