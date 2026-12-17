with Ada.Text_IO;
with Interfaces;
with Replay;

package body Orbit_Replay is

   package R is new Replay (Real);

   Which : Positive := 1;
   --  The function that the callback calls (test code, one task).

   function Ok (V : Real) return R.Outcome is (Ok => True, Value => V);

   function Conv (X : J.Result) return R.Outcome is
     (if X.Ok then Ok (X.Value) else (Ok => False, Err => X.Err));
   function Conv (X : K.Result) return R.Outcome is
     (if X.Ok then Ok (X.Value) else (Ok => False, Err => X.Err));
   function Conv (X : M.Result) return R.Outcome is
     (if X.Ok then Ok (X.Value) else (Ok => False, Err => X.Err));

   function Rates (Field : String; X : J.Rates_Result) return R.Outcome is
   begin
      if not X.Ok then
         return (Ok => False, Err => X.Err);
      end if;
      return (if Field = "raan_dot" then Ok (X.Rates.Raan_Dot)
              elsif Field = "argp_dot" then Ok (X.Rates.Argp_Dot)
              else Ok (X.Rates.Mean_Anomaly_Dot));
   end Rates;

   function Hohmann (Field : String; X : M.Hohmann_Result)
      return R.Outcome is
   begin
      if not X.Ok then
         return (Ok => False, Err => X.Err);
      end if;
      return (if Field = "dv1" then Ok (X.Transfer.Dv1)
              elsif Field = "dv2" then Ok (X.Transfer.Dv2)
              else Ok (X.Transfer.Tof));
   end Hohmann;

   function Bi (Field : String; X : M.Bi_Elliptic_Result)
      return R.Outcome is
   begin
      if not X.Ok then
         return (Ok => False, Err => X.Err);
      end if;
      return (if Field = "dv1" then Ok (X.Transfer.Dv1)
              elsif Field = "dv2" then Ok (X.Transfer.Dv2)
              elsif Field = "dv3" then Ok (X.Transfer.Dv3)
              else Ok (X.Transfer.Tof));
   end Bi;

   function Revs (X : Real) return Interfaces.Unsigned_32 is
     (if X >= 4_294_967_295.0 then Interfaces.Unsigned_32'Last
      else Interfaces.Unsigned_32 (X));
   --  The f32 value of the largest revs rounds up to 2**32.

   function Call
     (O, F : String; A : R.Real_Vectors.Vector) return R.Outcome
   is
      pragma Unreferenced (O);
      function P (I : Positive) return Real is (A.Element (I));
   begin
      case Which is
         when 1  => return Rates (F, J.J2_Rates (P (1), P (2), P (3), P (4), P (5), P (6)));
         when 2  => return Conv (J.Sun_Synchronous_Inclination
                                   (P (1), P (2), P (3), P (4), P (5), P (6)));
         when 3  => return Conv (J.Nodal_Period (P (1), P (2), P (3), P (4), P (5), P (6)));
         when 4  => return Conv (J.Apsidal_Period (P (1), P (2), P (3), P (4), P (5), P (6)));
         when 5  => return Conv (J.Sun_Synchronous_Semi_Major_Axis
                                   (P (1), P (2), P (3), P (4), P (5), P (6)));
         when 6  => return Conv (K.Eccentric_From_Mean (P (1), P (2)));
         when 7  => return Conv (K.Hyperbolic_From_Mean (P (1), P (2)));
         when 8  => return Conv (K.True_From_Parabolic_Mean (P (1)));
         when 9  => return Conv (K.Parabolic_Mean_From_True (P (1)));
         when 10 => return Conv (K.True_From_Mean (P (1), P (2)));
         when 11 => return Conv (K.Time_Of_Flight (P (1), P (2), P (3), P (4), P (5)));
         when 12 => return Conv (K.True_At_Time (P (1), P (2), P (3), P (4), P (5)));
         when 13 => return Hohmann (F, M.Hohmann (P (1), P (2), P (3)));
         when 14 => return Bi (F, M.Bielliptic (P (1), P (2), P (3), P (4)));
         when 15 => return Conv (M.Plane_Change (P (1), P (2)));
         when 16 => return Conv (M.Combined_Plane_Change (P (1), P (2), P (3)));
         when 17 => return Conv (M.Departure_Delta_V (P (1), P (2), P (3)));
         when 18 =>
            return Hohmann (F, M.Phasing
              (P (1), P (2), Revs (P (3)), P (4)));
         when others => return Conv (M.Rendezvous_Phase_Angle (P (1), P (2), P (3)));
      end case;
   end Call;

   function Run_All (Values, Data_Dir, Suffix : String) return Natural is
      Total : Natural := 0;

      procedure Go (File, Name : String; N : Positive) is
      begin
         Which := N;
         declare
            Z : constant R.Report := R.Run (File, Name, Call'Access);
         begin
            Total := Total + Z.Failures;
            if Z.Failures > 0 then
               Ada.Text_IO.Put_Line
                 (Name & ":" & Natural'Image (Z.Failures) & " failed, first: "
                  & Z.First_Failure);
            end if;
         end;
      end Go;

      Periods : constant String := Data_Dir & "j2_periods" & Suffix & ".tsv";
      Flight  : constant String := Data_Dir & "time_of_flight" & Suffix & ".tsv";
      Phase   : constant String := Data_Dir & "phasing" & Suffix & ".tsv";
   begin
      Go (Values, "j2_rates", 1);
      Go (Values, "sun_synchronous_inclination", 2);
      Go (Periods, "nodal_period", 3);
      Go (Periods, "apsidal_period", 4);
      Go (Periods, "sun_synchronous_semi_major_axis", 5);
      Go (Values, "eccentric_from_mean", 6);
      Go (Values, "hyperbolic_from_mean", 7);
      Go (Values, "true_from_parabolic_mean", 8);
      Go (Values, "parabolic_mean_from_true", 9);
      Go (Values, "true_from_mean", 10);
      Go (Flight, "time_of_flight", 11);
      Go (Flight, "true_at_time", 12);
      Go (Values, "hohmann", 13);
      Go (Values, "bielliptic", 14);
      Go (Values, "plane_change", 15);
      Go (Values, "combined_plane_change", 16);
      Go (Phase, "departure_delta_v", 17);
      Go (Phase, "phasing", 18);
      Go (Phase, "rendezvous_phase_angle", 19);
      return Total;
   end Run_All;

end Orbit_Replay;
