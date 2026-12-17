with Ada.Numerics;
with Ada.Text_IO; use Ada.Text_IO;
with Ricemath_Orbit;
with Ricemath_Orbit.Types;
with Ricemath_Orbit.Anomaly;
with Ricemath_Orbit.Kepler;
with Ricemath_Orbit.Maneuver;
with Ricemath_Orbit.Propagate;

procedure Orbit_Example is
   package Ty is new Ricemath_Orbit.Types (Long_Float);
   package A is new Ricemath_Orbit.Anomaly (Long_Float);
   package K is new Ricemath_Orbit.Kepler (Long_Float);
   package M is new Ricemath_Orbit.Maneuver (Long_Float, Ty);
   package P is new Ricemath_Orbit.Propagate (Long_Float, Ty);
   package Numbers is new Ada.Text_IO.Float_IO (Long_Float);
   Burn : constant M.Hohmann_Result := M.Hohmann (7000.0, 42164.0, 398600.4418);
   Initial : constant Ty.State := (R => [1.0, 0.0, 0.0], V => [0.0, 1.0, 0.0]);
   Next : constant P.State_Result := P.Propagate (Initial, Ada.Numerics.Pi / 2.0, 1.0);
   Angle : constant A.Result := A.True_From_Eccentric (1.0, 0.1);
   Bad : constant K.Result := K.Eccentric_From_Mean (1.0, 1.5);
   procedure Show (Label : String; Value : Long_Float) is
   begin
      Put (Label);
      Numbers.Put (Value, Fore => 1, Aft => 4, Exp => 0);
      New_Line;
   end Show;
begin
   if not Burn.Ok or else not Next.Ok or else not Angle.Ok then
      raise Program_Error with "example inputs must succeed";
   end if;
   Show ("first burn (km/s): ", Burn.Transfer.Dv1);
   Show ("second burn (km/s): ", Burn.Transfer.Dv2);
   Show ("flight time (s): ", Burn.Transfer.Tof);
   Show ("next y: ", Next.Value.R (2));
   Show ("true anomaly (rad): ", Angle.Value);
   if Bad.Ok then
      raise Program_Error with "invalid eccentricity must fail";
   end if;
   Put_Line (Ricemath_Orbit.Display (Bad.Err));
end Orbit_Example;
