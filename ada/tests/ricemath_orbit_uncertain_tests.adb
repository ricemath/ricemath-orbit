with Ada.Directories;
with Ada.Strings.Fixed;
with Ada.Text_IO;
with AUnit.Assertions; use AUnit.Assertions;
with Ricemath_Orbit.Anomaly;
with Ricemath_Orbit.Float_Ops;
with Ricemath_Orbit.Classical;
with Ricemath_Orbit.Equinoctial;
with Ricemath_Orbit.J2;
with Ricemath_Orbit.Kepler;
with Ricemath_Orbit.Maneuver;
with Ricemath_Orbit.Measured_Anomaly;
with Ricemath_Orbit.Measured_Extra;
with Ricemath_Orbit.Measured_Orbit;
with Ricemath_Orbit.Propagate;
with Ricemath_Orbit.Stumpff;
with Ricemath_Orbit.Types;
with Ricemath_Orbit.Uncertain;

package body Ricemath_Orbit_Uncertain_Tests is

   use Ricemath_Orbit;

   package A64 is new Ricemath_Orbit.Anomaly (Long_Float);
   package A32 is new Ricemath_Orbit.Anomaly (Float);
   package U64 is new Ricemath_Orbit.Uncertain (Long_Float);
   package M64 is new Ricemath_Orbit.Measured_Anomaly (Long_Float, A64, U64);
   subtype Measured is U64.Measured;
   package Ty64 is new Ricemath_Orbit.Types (Long_Float);
   package K64 is new Ricemath_Orbit.Kepler (Long_Float);
   package Eq64 is new Ricemath_Orbit.Equinoctial (Long_Float, Ty64, A64);
   package J64 is new Ricemath_Orbit.J2 (Long_Float, Ty64);
   package Man64 is new Ricemath_Orbit.Maneuver (Long_Float, Ty64);
   package Cl64 is new Ricemath_Orbit.Classical (Long_Float, Ty64, K64, A64);
   package Pr64 is new Ricemath_Orbit.Propagate (Long_Float, Ty64);
   package St64 is new Ricemath_Orbit.Stumpff (Long_Float);
   package MO is new Ricemath_Orbit.Measured_Orbit
     (Long_Float, K64, Eq64, J64, Man64, Cl64, U64);
   package MX is new Ricemath_Orbit.Measured_Extra (Long_Float, Man64, Ty64, K64, Cl64, Eq64, Pr64, St64, U64);
   package Ops is new Ricemath_Orbit.Float_Ops (Long_Float);
   use type U64.Note_Kind;

   function Ref_Path return String is
     (if Ada.Directories.Exists ("tests/data/uncertain_reference.tsv")
      then "tests/data/uncertain_reference.tsv"
      else "../tests/data/uncertain_reference.tsv");

   function Close (A, B : Long_Float) return Boolean is
     (abs (A - B) <= 1.0e-12 * Long_Float'Max (abs B, 1.0));

   function Field (Line : String; N : Positive) return String is
      First : Positive := Line'First;
      Count : Positive := 1;
   begin
      for I in Line'Range loop
         if Line (I) = ASCII.HT then
            if Count = N then
               return Line (First .. I - 1);
            end if;
            Count := Count + 1;
            First := I + 1;
         end if;
      end loop;
      return Line (First .. Line'Last);
   end Field;

   function Call
     (Name : String; A, E : Long_Float; Std_A, Std_E : Long_Float)
      return U64.Propagated
   is
      X  : constant Measured := (A, Std_A);
      Ec : constant Measured := (E, Std_E);
   begin
      if Name = "true_from_eccentric" then
         return M64.True_From_Eccentric (X, Ec);
      elsif Name = "eccentric_from_true" then
         return M64.Eccentric_From_True (X, Ec);
      elsif Name = "mean_from_eccentric" then
         return M64.Mean_From_Eccentric (X, Ec);
      elsif Name = "true_from_hyperbolic" then
         return M64.True_From_Hyperbolic (X, Ec);
      elsif Name = "hyperbolic_from_true" then
         return M64.Hyperbolic_From_True (X, Ec);
      end if;
      return M64.Mean_From_Hyperbolic (X, Ec);
   end Call;

   function Is_Anomaly (Name : String) return Boolean is
     (Name in "true_from_eccentric" | "eccentric_from_true"
        | "mean_from_eccentric" | "true_from_hyperbolic"
        | "hyperbolic_from_true" | "mean_from_hyperbolic");

   procedure Test_Reference
     (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
      F    : Ada.Text_IO.File_Type;
      Rows : Natural := 0;
   begin
      Ada.Text_IO.Open (F, Ada.Text_IO.In_File, Ref_Path);
      while not Ada.Text_IO.End_Of_File (F) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (F);
         begin
            if Line'Length > 0 and then Line (Line'First) /= '#'
              and then Is_Anomaly (Field (Line, 1))
            then
               declare
                  Ins   : constant String := Field (Line, 3);
                  Comma : constant Natural :=
                    Ada.Strings.Fixed.Index (Ins, ",");
                  A     : constant Long_Float :=
                    Long_Float'Value (Ins (Ins'First .. Comma - 1));
                  E     : constant Long_Float :=
                    Long_Float'Value (Ins (Comma + 1 .. Ins'Last));
                  Slot  : constant Natural := Natural'Value (Field (Line, 2));
                  --  A unit deviation on one input, the other exact: the
                  --  standard deviation is the absolute derivative.
                  R     : constant U64.Propagated :=
                    Call (Field (Line, 1), A, E,
                          (if Slot = 0 then 1.0 else 0.0),
                          (if Slot = 1 then 1.0 else 0.0));
                  Plain : constant Long_Float :=
                    Long_Float'Value (Field (Line, 4));
                  D     : constant Long_Float :=
                    Long_Float'Value (Field (Line, 5));
               begin
                  Assert (R.Ok, "ok " & Field (Line, 1));
                  Assert (Close (U64.Value (R.Item), Plain), "value");
                  Assert (Close (R.Grad (Slot + 1), D), "gradient");
                  Assert (Close (U64.Std_Dev (R.Item), abs D), "std_dev");
                  Rows := Rows + 1;
               end;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (F);
      Assert (Rows >= 12, "anomaly rows were checked");
   end Test_Reference;

   procedure Test_Plain_Compatible
     (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
      P   : constant A64.Result := A64.True_From_Eccentric (0.5, 0.3);
      M   : constant U64.Propagated :=
        M64.True_From_Eccentric ((0.5, 0.01), (0.3, 0.0));
      P32 : constant A32.Result := A32.Mean_From_Eccentric (0.5, 0.3);
   begin
      Assert (P.Ok and then P32.Ok and then M.Ok, "ok");
      Assert (U64.Value (M.Item) = P.Value, "nominal bits");
      Assert (A64.True_From_Eccentric (1.0, 1.0).Err.Kind = Invalid_Input,
              "plain error unchanged");
   end Test_Plain_Compatible;

   procedure Test_Covariance (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Corr : U64.Correlation := U64.Identity;
      Ind, Cor, Half, Exact : U64.Propagated;
      X  : constant Measured := (0.5, 0.01);
      E  : constant Measured := (0.3, 0.02);
      Gx, Ge : Long_Float;
   begin
      Ind := M64.Mean_From_Eccentric (X, E);
      Gx := Ind.Grad (1);
      Ge := Ind.Grad (2);
      Assert (Close (U64.Std_Dev (Ind.Item),
                     Ops.Sqrt ((Gx * 0.01) ** 2 + (Ge * 0.02) ** 2)),
              "independent");
      Corr (1, 2) := 0.6;
      Corr (2, 1) := 0.6;
      Cor := M64.Mean_From_Eccentric (X, E, Corr);
      Assert (Close (U64.Std_Dev (Cor.Item),
                     Ops.Sqrt ((Gx * 0.01) ** 2 + (Ge * 0.02) ** 2
                               + 2.0 * 0.6 * Gx * 0.01 * Ge * 0.02)),
              "correlated");
      Half := M64.Mean_From_Eccentric (X, (0.3, 0.0));
      Assert (Close (U64.Std_Dev (Half.Item), abs (Gx * 0.01)),
              "partly exact");
      Exact := M64.Mean_From_Eccentric ((0.5, 0.0), (0.3, 0.0));
      Assert (U64.Std_Dev (Exact.Item) = 0.0, "all exact");
      Corr (2, 1) := 0.5;
      Assert (not M64.Mean_From_Eccentric (X, E, Corr).Ok, "asymmetric");
   end Test_Covariance;

   procedure Test_Errors (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Inf : constant Long_Float := Ops.Infinity;
      R   : U64.Propagated;
      W   : U64.Propagated;
      Bads : constant array (1 .. 3) of Long_Float :=
        [-1.0, Inf, Ops.NaN];
   begin
      for Bad of Bads loop
         R := M64.True_From_Eccentric ((0.5, Bad), (0.3, 0.0));
         Assert (not R.Ok and then R.Err.Kind = Invalid_Input
                 and then Image (R.Err.Name) = "std_dev", "std_dev named");
      end loop;
      R := M64.True_From_Eccentric ((0.5, 0.0), (1.5, 0.0));
      Assert (not R.Ok and then Image (R.Err.Name) = "e", "nominal reason");
      W := M64.True_From_Eccentric ((0.5, 0.0), (0.99, 0.01));
      Assert (W.Ok, "range warning is no error");
      Assert (U64.Image (U64.Note_Of (W.Item)) = "near_limit: e",
              "note image");
      W := M64.Mean_From_Hyperbolic ((1.0, 0.0), (1.01, 0.01));
      Assert (U64.Image (U64.Note_Of (W.Item)) = "near_limit: e",
              "hyperbola");
   end Test_Errors;

   Slope_Step : constant Long_Float := 1.0e-4;

   function Two_Sided (Sides : U64.Side_Array) return U64.Gradient is
     ([1 => (if Sides (1) < 0 then 1.0 else 2.0), others => 0.0]);

   procedure Test_Seams (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      S    : U64.Input_Set;
      Seam : U64.Seam_Array (1 .. 1);
      R    : U64.Propagated;
   begin
      S.Count := 1;
      S.Names (1) := To_Text ("x");
      S.Std_Dev (1) := 0.1;
      Seam (1) := (Name => To_Text ("x"), Distance => 0.05, Std_Dev => 0.1,
                   Step => Slope_Step, Side => -1);
      R := U64.Make_With_Seams
        (0.0, Seam, Two_Sided'Access, S, (others => <>));
      Assert (R.Ok and then U64.Is_Available (R.Item), "corner available");
      Assert (U64.Note_Of (R.Item).Kind = U64.Near_Limit, "corner note");
      Assert (Close (R.Grad (1), 2.0 * (0.2 + Slope_Step) / 0.2), "scaled");
      Assert (Close (U64.Std_Dev (R.Item), 0.2 + Slope_Step), "u + s");
      Seam (1).Step := 0.5;
      R := U64.Make_With_Seams
        (0.0, Seam, Two_Sided'Access, S, (others => <>));
      Assert (not U64.Is_Available (R.Item), "jump is unavailable");
      Assert (U64.Image (U64.Note_Of (R.Item))'Length > 12, "reason shown");
      begin
         declare
            V : constant Long_Float := U64.Value (R.Item);
         begin
            Assert (False, "read must raise" & Long_Float'Image (V));
         end;
      exception
         when U64.Unavailable_Error => null;
      end;
      S.Std_Dev (1) := 0.0;
      Seam (1).Std_Dev := 0.0;
      Seam (1).Distance := 0.0;
      Seam (1).Step := 0.0;
      R := U64.Make_With_Seams
        (0.0, Seam, Two_Sided'Access, S, (others => <>));
      Assert (R.Ok and then U64.Std_Dev (R.Item) = 0.0, "zero uncertainty");
   end Test_Seams;

   --  Measured_Orbit overloads: name, inputs (up to 6), deviations.
   type Vec is array (1 .. 10) of Long_Float;

   function Call_Orbit
     (Name : String; V, Sd : Vec; Corr : U64.Correlation := U64.Identity)
      return U64.Propagated
   is
      function M (N : Positive) return Measured is ((V (N), Sd (N)));
   begin
      if Name = "eccentric_from_mean" then
         return MO.Eccentric_From_Mean (M (1), M (2), Corr);
      elsif Name = "hyperbolic_from_mean" then
         return MO.Hyperbolic_From_Mean (M (1), M (2), Corr);
      elsif Name = "parabolic_mean_from_true" then
         return MO.Parabolic_Mean_From_True (M (1), Corr);
      elsif Name = "flight_path_angle" then
         return MO.Flight_Path_Angle (M (1), M (2), Corr);
      elsif Name = "combined_plane_change" then
         return MO.Combined_Plane_Change (M (1), M (2), M (3), Corr);
      elsif Name = "departure_delta_v" then
         return MO.Departure_Delta_V (M (1), M (2), M (3), Corr);
      elsif Name = "mean_longitude_from_true" then
         return MO.Mean_Longitude_From_True (M (1), M (2), M (3), Corr);
      elsif Name = "eccentric_longitude_from_mean" then
         return MO.Eccentric_Longitude_From_Mean (M (1), M (2), M (3), Corr);
      elsif Name in "hohmann:dv1" | "hohmann:dv2" | "hohmann:tof" then
         declare
            H : constant MO.Hohmann_Propagated :=
              MO.Hohmann (M (1), M (2), M (3), Corr);
         begin
            if not H.Ok then
               return (Ok => False, Err => H.Err);
            end if;
            return (if Name = "hohmann:dv1" then H.Dv1
                    elsif Name = "hohmann:dv2" then H.Dv2 else H.Tof);
         end;
      elsif Name in "j2_rates:raan_dot" | "j2_rates:argp_dot"
        | "j2_rates:mean_anomaly_dot"
      then
         declare
            H : constant MO.J2_Rates_Propagated :=
              MO.J2_Rates (M (1), M (2), M (3), M (4), M (5), M (6), Corr);
         begin
            if not H.Ok then
               return (Ok => False, Err => H.Err);
            end if;
            return (if Name = "j2_rates:raan_dot" then H.Raan_Dot
                    elsif Name = "j2_rates:argp_dot" then H.Argp_Dot
                    else H.Mean_Anomaly_Dot);
         end;
      elsif Name in "bielliptic:dv1" | "bielliptic:dv2" | "bielliptic:dv3"
        | "bielliptic:tof"
      then
         declare
            H : constant MX.Bielliptic_Propagated :=
              MX.Bielliptic (M (1), M (2), M (3), M (4), Corr);
         begin
            if not H.Ok then
               return (Ok => False, Err => H.Err);
            end if;
            return (if Name = "bielliptic:dv1" then H.Dv1
                    elsif Name = "bielliptic:dv2" then H.Dv2
                    elsif Name = "bielliptic:dv3" then H.Dv3 else H.Tof);
         end;
      elsif Name in "delaunay:big_l" | "delaunay:big_g" | "delaunay:big_h"
        | "delaunay:l" | "delaunay:g" | "delaunay:h"
      then
         declare
            H : constant MX.Delaunay_Propagated :=
              MX.Classical_To_Delaunay
                (M (1), M (2), M (3), M (4), M (5), M (6), M (7), Corr);
         begin
            if not H.Ok then
               return (Ok => False, Err => H.Err);
            end if;
            return (if Name = "delaunay:big_l" then H.Big_L
                    elsif Name = "delaunay:big_g" then H.Big_G
                    elsif Name = "delaunay:big_h" then H.Big_H
                    elsif Name = "delaunay:l" then H.L
                    elsif Name = "delaunay:g" then H.G else H.H);
         end;
      elsif Name in "delaunay_inverse:p" | "delaunay_inverse:e"
        | "delaunay_inverse:i" | "delaunay_inverse:nu"
      then
         declare
            H : constant MX.Classical_Propagated :=
              MX.Delaunay_To_Classical
                (M (1), M (2), M (3), M (4), M (5), M (6), M (7), Corr);
         begin
            if not H.Ok then
               return (Ok => False, Err => H.Err);
            end if;
            return (if Name = "delaunay_inverse:p" then H.P
                    elsif Name = "delaunay_inverse:e" then H.E
                    elsif Name = "delaunay_inverse:i" then H.I else H.Nu);
         end;
      elsif Name = "universal_anomaly" then
         return MX.Universal_Anomaly (M (1), M (2), M (3), M (4), M (5), Corr);
      elsif Name = "radius_at_true" then
         return MO.Radius_At_True (M (1), M (2), M (3), Corr);
      elsif Name = "speed_at_true" then
         return MO.Speed_At_True (M (1), M (2), M (3), M (4), Corr);
      elsif Name = "true_at_radius" then
         return MO.True_At_Radius (M (1), M (2), M (3), Corr);
      elsif Name = "plane_change" then
         return MO.Plane_Change (M (1), M (2), Corr);
      elsif Name = "rendezvous_phase_angle" then
         return MO.Rendezvous_Phase_Angle (M (1), M (2), M (3), Corr);
      elsif Name = "true_from_parabolic_mean" then
         return MO.True_From_Parabolic_Mean (M (1), Corr);
      elsif Name = "sun_synchronous_inclination" then
         return MO.Sun_Synchronous_Inclination
           (M (1), M (2), M (3), M (4), M (5), M (6), Corr);
      elsif Name = "sun_synchronous_semi_major_axis" then
         return MO.Sun_Synchronous_Semi_Major_Axis
           (M (1), M (2), M (3), M (4), M (5), M (6), Corr);
      elsif Name = "true_longitude_from_mean" then
         return MO.True_Longitude_From_Mean (M (1), M (2), M (3), Corr);
      elsif Name = "stumpff_c2" then
         return MO.Stumpff_C2 (M (1), Corr);
      elsif Name = "stumpff_c3" then
         return MO.Stumpff_C3 (M (1), Corr);
      elsif Name in "phasing:dv" | "phasing:tof" then
         --  The reference rows use two revolutions.
         declare
            H : constant MO.Hohmann_Propagated :=
              MO.Phasing (M (1), M (2), 2, M (3), Corr);
         begin
            if not H.Ok then
               return (Ok => False, Err => H.Err);
            end if;
            return (if Name = "phasing:dv" then H.Dv1 else H.Tof);
         end;
      elsif Name = "nodal_period" then
         return MO.Nodal_Period
           (M (1), M (2), M (3), M (4), M (5), M (6), Corr);
      end if;
      return MO.Apsidal_Period
        (M (1), M (2), M (3), M (4), M (5), M (6), Corr);
   end Call_Orbit;

   function Is_Orbit (Name : String) return Boolean is
     (Name in "eccentric_from_mean" | "hyperbolic_from_mean"
        | "parabolic_mean_from_true" | "flight_path_angle"
        | "combined_plane_change" | "departure_delta_v"
        | "mean_longitude_from_true" | "eccentric_longitude_from_mean"
        | "nodal_period" | "apsidal_period" | "hohmann:dv1" | "hohmann:dv2"
        | "radius_at_true" | "speed_at_true" | "true_at_radius"
        | "plane_change" | "rendezvous_phase_angle"
        | "true_from_parabolic_mean" | "sun_synchronous_inclination"
        | "sun_synchronous_semi_major_axis"
        | "true_longitude_from_mean" | "stumpff_c2" | "stumpff_c3"
        | "phasing:dv" | "phasing:tof"
        | "bielliptic:dv1" | "bielliptic:dv2" | "bielliptic:dv3"
        | "bielliptic:tof" | "universal_anomaly"
        | "delaunay:big_l" | "delaunay:big_g" | "delaunay:big_h"
        | "delaunay:l" | "delaunay:g" | "delaunay:h"
        | "delaunay_inverse:p" | "delaunay_inverse:e"
        | "delaunay_inverse:i" | "delaunay_inverse:nu"
        | "hohmann:tof" | "j2_rates:raan_dot" | "j2_rates:argp_dot"
        | "j2_rates:mean_anomaly_dot");

   function Parse (Ins : String) return Vec is
      R     : Vec := [others => 0.0];
      First : Positive := Ins'First;
      N     : Positive := 1;
   begin
      for I in Ins'Range loop
         if Ins (I) = ',' then
            R (N) := Long_Float'Value (Ins (First .. I - 1));
            N := N + 1;
            First := I + 1;
         end if;
      end loop;
      R (N) := Long_Float'Value (Ins (First .. Ins'Last));
      return R;
   end Parse;


   --  The forms without reference rows: the gradient of each output against
   --  a central difference of the plain value, with correlated inputs.
   type Extra_Call is access function (V : Vec) return U64.Propagated;

   function X_Ctos (V : Vec) return U64.Propagated is
     (MX.Classical_To_State
        ((V (1), 0.0), (V (2), 0.0), (V (3), 0.0), (V (4), 0.0),
         (V (5), 0.0), (V (6), 0.0), (V (7), 0.0)).V (2));
   function X_Etos (V : Vec) return U64.Propagated is
     (MX.Equinoctial_To_State
        ((V (1), 0.0), (V (2), 0.0), (V (3), 0.0), (V (4), 0.0),
         (V (5), 0.0), (V (6), 0.0), (V (7), 0.0)).V (1));
   function X_Tfm (V : Vec) return U64.Propagated is
     (MX.True_From_Mean ((V (1), 0.0), (V (2), 0.0)));
   function X_Tof (V : Vec) return U64.Propagated is
     (MX.Time_Of_Flight
        ((V (1), 0.0), (V (2), 0.0), (V (3), 0.0), (V (4), 0.0),
         (V (5), 0.0)));
   function X_Tat (V : Vec) return U64.Propagated is
     (MX.True_At_Time
        ((V (1), 0.0), (V (2), 0.0), (V (3), 0.0), (V (4), 0.0),
         (V (5), 0.0)));
   function X_J2s (V : Vec) return U64.Propagated is
     (MX.Propagate_J2_Secular
        ((V (1), 0.0), (V (2), 0.0), (V (3), 0.0), (V (4), 0.0),
         (V (5), 0.0), (V (6), 0.0), (V (7), 0.0), (V (8), 0.0),
         (V (9), 0.0), (V (10), 0.0)).Argp);

   procedure Check_Gradient (F : Extra_Call; V : Vec; N : Positive) is
      R : constant U64.Propagated := F (V);
   begin
      Assert (R.Ok, "extra form is ok");
      for I in 1 .. N loop
         declare
            H  : constant Long_Float := 1.0e-6 * Long_Float'Max (abs V (I), 1.0);
            Up : Vec := V;
            Dn : Vec := V;
         begin
            Up (I) := V (I) + H;
            Dn (I) := V (I) - H;
            declare
               A : constant U64.Propagated := F (Up);
               B : constant U64.Propagated := F (Dn);
               Fd : constant Long_Float :=
                 (U64.Value (A.Item) - U64.Value (B.Item)) / (2.0 * H);
            begin
               Assert (abs (R.Grad (I) - Fd) <= 1.0e-5 * Long_Float'Max (abs Fd, 1.0),
                       "gradient against central difference");
            end;
         end;
      end loop;
   end Check_Gradient;

   procedure Test_Extra_Gradients
     (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
   begin
      Check_Gradient
        (X_Ctos'Access, [7000.0, 0.1, 0.5, 1.0, 0.7, 0.9, 398600.4418,
                         others => 0.0], 7);
      Check_Gradient
        (X_Etos'Access, [7000.0, 0.05, 0.03, 0.1, 0.2, 1.1, 398600.4418,
                         others => 0.0], 7);
      Check_Gradient (X_Tfm'Access, [1.0, 0.3, others => 0.0], 2);
      Check_Gradient (X_Tof'Access, [1.0, 0.3, 0.2, 1.0, 1.0, others => 0.0], 5);
      Check_Gradient (X_Tat'Access, [1.0, 0.3, 0.2, 0.5, 1.0, others => 0.0], 5);
      Check_Gradient
        (X_J2s'Access, [7000.0, 0.1, 0.9, 1.0, 0.7, 0.5, 3600.0, 398600.4418,
                        1.08263e-3, 6378.137], 10);
   end Test_Extra_Gradients;

   procedure Test_Orbit_Reference
     (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
      F    : Ada.Text_IO.File_Type;
      Rows : Natural := 0;
   begin
      Ada.Text_IO.Open (F, Ada.Text_IO.In_File, Ref_Path);
      while not Ada.Text_IO.End_Of_File (F) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (F);
         begin
            if Line'Length > 0 and then Line (Line'First) /= '#'
              and then Is_Orbit (Field (Line, 1))
            then
               declare
                  V     : constant Vec := Parse (Field (Line, 3));
                  Slot  : constant Natural := Natural'Value (Field (Line, 2));
                  Sd    : constant Vec :=
                    [for I in 1 .. 10 => (if I = Slot + 1 then 1.0 else 0.0)];
                  R     : constant U64.Propagated :=
                    Call_Orbit (Field (Line, 1), V, Sd);
                  Plain : constant Long_Float :=
                    Long_Float'Value (Field (Line, 4));
                  D     : constant Long_Float :=
                    Long_Float'Value (Field (Line, 5));
               begin
                  Assert (R.Ok, "ok " & Field (Line, 1));
                  Assert (Close (U64.Value (R.Item), Plain),
                          "value " & Field (Line, 1));
                  Assert (Close (R.Grad (Slot + 1), D),
                          "gradient " & Field (Line, 1));
                  Assert (Close (U64.Std_Dev (R.Item), abs D), "std_dev");
                  Rows := Rows + 1;
               end;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (F);
      Assert (Rows = 150 + 32 + 56 + 10, "orbit rows were checked");
   end Test_Orbit_Reference;

   procedure Test_Orbit_Cases (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Corr : U64.Correlation := U64.Identity;
      P    : constant Man64.Result := Man64.Departure_Delta_V (3.0, 2.0, 1.5);
      Ex   : constant U64.Propagated :=
        MO.Departure_Delta_V ((3.0, 0.0), (2.0, 0.0), (1.5, 0.0));
      Ind  : U64.Propagated;
      Cor  : U64.Propagated;
      Near : U64.Propagated;
      Pole : U64.Propagated;
      Bad  : U64.Propagated;
   begin
      Assert (Ex.Ok and then P.Ok and then U64.Value (Ex.Item) = P.Value,
              "value bits equal plain result");
      Ind := MO.Departure_Delta_V ((3.0, 0.1), (2.0, 0.2), (1.5, 0.0));
      Corr (1, 2) := 0.5;
      Corr (2, 1) := 0.5;
      Cor := MO.Departure_Delta_V ((3.0, 0.1), (2.0, 0.2), (1.5, 0.0), Corr);
      Assert
        (Close (U64.Std_Dev (Cor.Item),
                Ops.Sqrt ((Ind.Grad (1) * 0.1) ** 2
                          + (Ind.Grad (2) * 0.2) ** 2
                          + 2.0 * 0.5 * Ind.Grad (1) * 0.1
                            * Ind.Grad (2) * 0.2)),
         "correlated variance uses the full gradient");
      Near := MO.Eccentric_From_Mean ((1.0, 0.0), (0.99, 0.01));
      Assert (Near.Ok and then U64.Image (U64.Note_Of (Near.Item))
              = "near_limit: e", "near limit note");
      Pole := MO.Combined_Plane_Change ((5.0, 0.1), (5.0, 0.1), (0.0, 0.0));
      Assert (Pole.Ok and then not U64.Is_Available (Pole.Item),
              "corner is unavailable");
      declare
         Pl : constant U64.Propagated :=
           MO.Plane_Change ((7.0, 0.0), (3.1, 0.05));
         Rd : constant U64.Propagated :=
           MO.Radius_At_True ((1.2, 0.0), (0.3, 0.0), (0.4, 0.0));
         Rp : constant Cl64.Result := Cl64.Radius_At_True (1.2, 0.3, 0.4);
         Ta : constant U64.Propagated :=
           MO.True_At_Radius ((1.0, 0.1), (0.5, 0.0), (2.0 / 3.0, 0.1));
         C1 : U64.Propagated;
         C2 : U64.Propagated;
      begin
         Assert (Pl.Ok and then U64.Image (U64.Note_Of (Pl.Item))
                 = "near_limit: angle", "plane change near limit");
         Assert (Rd.Ok and then Rp.Ok and then U64.Value (Rd.Item) = Rp.Value,
                 "second half value bits equal plain result");
         Assert (Ta.Ok, "true at radius at the acos corner");
         C1 := MO.Speed_At_True
           ((1.2, 0.1), (0.3, 0.05), (0.4, 0.02), (2.0, 0.1));
         Corr (1, 2) := 0.0;
         Corr (2, 1) := 0.0;
         Corr (3, 4) := -0.4;
         Corr (4, 3) := -0.4;
         C2 := MO.Speed_At_True
           ((1.2, 0.1), (0.3, 0.05), (0.4, 0.02), (2.0, 0.1), Corr);
         Assert
           (Close (U64.Std_Dev (C2.Item),
                   Ops.Sqrt ((C1.Grad (1) * 0.1) ** 2
                             + (C1.Grad (2) * 0.05) ** 2
                             + (C1.Grad (3) * 0.02) ** 2
                             + (C1.Grad (4) * 0.1) ** 2
                             + 2.0 * (-0.4) * C1.Grad (3) * 0.02
                               * C1.Grad (4) * 0.1)),
            "second half correlated variance");
      end;
      Bad := MO.Eccentric_From_Mean ((1.0, 0.0), (1.5, 0.0));
      Assert (not Bad.Ok and then Image (Bad.Err.Name) = "e",
              "plain error unchanged");
      Bad := MO.Nodal_Period
        ((1.3, -1.0), (0.1, 0.0), (0.5, 0.0), (1.0, 0.0), (0.001, 0.0),
         (0.7, 0.0));
      Assert (not Bad.Ok and then Image (Bad.Err.Name) = "std_dev",
              "std_dev named");
   end Test_Orbit_Cases;

   overriding procedure Register_Tests (T : in out Test_Case) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine
        (T, Test_Reference'Access, "Measured calls match the reference");
      Register_Routine
        (T, Test_Plain_Compatible'Access, "Plain calls are unchanged");
      Register_Routine
        (T, Test_Covariance'Access, "Covariance and exact inputs");
      Register_Routine
        (T, Test_Errors'Access, "Errors and range warnings");
      Register_Routine (T, Test_Seams'Access, "Corners and jumps");
      Register_Routine
        (T, Test_Orbit_Reference'Access, "Orbit measured calls match");
      Register_Routine
        (T, Test_Extra_Gradients'Access, "Extra forms: gradient checks");
      Register_Routine
        (T, Test_Orbit_Cases'Access, "Orbit measured cases");
   end Register_Tests;

   overriding function Name (T : Test_Case) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Ricemath_Orbit.Uncertain");
   end Name;

end Ricemath_Orbit_Uncertain_Tests;
