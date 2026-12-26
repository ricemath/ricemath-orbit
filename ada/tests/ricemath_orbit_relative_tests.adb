with Ada.Directories;
with Ada.Strings.Unbounded; use Ada.Strings.Unbounded;
with Ada.Text_IO;
with AUnit.Assertions; use AUnit.Assertions;
with Interfaces;
with Fixture_Reader;
with Ricemath_Orbit.Float_Ops;
with Ricemath_Orbit.Low_Thrust;
with Ricemath_Orbit.Relative;
with Ricemath_Orbit.Types;

package body Ricemath_Orbit_Relative_Tests is

   use type Ricemath_Orbit.Error_Kind;

   package Ops is new Ricemath_Orbit.Float_Ops (Long_Float);
   package T64 is new Ricemath_Orbit.Types (Long_Float);
   package R64 is new Ricemath_Orbit.Relative (Long_Float, T64);
   package L64 is new Ricemath_Orbit.Low_Thrust (Long_Float);

   Eps : constant Long_Float := 2.0 ** (-52);

   function Root return String is
     (if Ada.Directories.Exists ("tests/data/relative.tsv")
      then "tests/" else "../tests/");

   type Fields is array (1 .. 14) of Unbounded_String;

   procedure Split (Line : String; F : out Fields) is
      First : Positive := Line'First;
      K : Natural := 0;
   begin
      for I in Line'Range loop
         if Line (I) = ASCII.HT then
            K := K + 1;
            F (K) := To_Unbounded_String (Line (First .. I - 1));
            First := I + 1;
         end if;
      end loop;
      K := K + 1;
      F (K) := To_Unbounded_String (Line (First .. Line'Last));
      Assert (K = 14, "malformed row: " & Line);
   end Split;

   function Num (F : Fields; I : Positive) return Long_Float is
      S : constant String := To_String (F (I));
   begin
      if S = "-" then
         return 0.0;
      elsif S = "nan" then
         return Ops.NaN;
      elsif S = "inf" then
         return Ops.Infinity;
      elsif S = "-inf" then
         return -Ops.Infinity;
      end if;
      return Long_Float'Value (S);
   end Num;

   --  One row: the value, or the error that the function gives.
   type Outcome (Ok : Boolean := True) is record
      case Ok is
         when True  => Value : Long_Float := 0.0;
         when False => Err   : Ricemath_Orbit.Error;
      end case;
   end record;

   function From (X : R64.Result) return Outcome is
     (if X.Ok then (Ok => True, Value => X.Value)
      else (Ok => False, Err => X.Err));

   function From (X : L64.Result) return Outcome is
     (if X.Ok then (Ok => True, Value => X.Value)
      else (Ok => False, Err => X.Err));

   function Digit (S : String; I : Positive) return Positive is
     (Character'Pos (S (S'First + I - 1)) - Character'Pos ('0') + 1);

   function Evaluate (F : Fields) return Outcome is
      Name : constant String := To_String (F (1));
      Var  : constant String := To_String (F (2));
      function A (I : Positive) return Long_Float is (Num (F, I + 2));
      V1 : constant T64.Vector := [A (3), A (4), A (5)];
      V2 : constant T64.Vector := [A (6), A (7), A (8)];
   begin
      if Name = "cw_state_transition" then
         declare
            M : constant R64.Matrix_Result :=
              R64.Cw_State_Transition (A (1), A (2));
         begin
            return (if M.Ok then
                      (Ok => True, Value => M.Value
                         (Digit (Var, 1), Digit (Var, 2)))
                    else (Ok => False, Err => M.Err));
         end;
      elsif Name = "cw_propagate" then
         declare
            S : constant R64.State_Result :=
              R64.Cw_Propagate (V1, V2, A (1), A (2));
            K : constant Positive := Digit (Var, 1);
         begin
            if not S.Ok then
               return (Ok => False, Err => S.Err);
            end if;
            return (Ok => True,
                    Value => (if K <= 3 then S.Value.R (K)
                              else S.Value.V (K - 3)));
         end;
      elsif Name = "cw_two_impulse" then
         declare
            S : constant R64.Two_Impulse_Result :=
              R64.Cw_Two_Impulse (V1, V2, A (1), A (2));
            K : constant Positive := Digit (Var, 4);
         begin
            if not S.Ok then
               return (Ok => False, Err => S.Err);
            end if;
            return (Ok => True,
                    Value => (if Var (Var'First + 2) = '1'
                              then S.Value.Dv1 (K) else S.Value.Dv2 (K)));
         end;
      elsif Name = "hill_drift_per_orbit" then
         return From (R64.Hill_Drift_Per_Orbit (A (1)));
      elsif Name = "hill_drift_rate" then
         return From (R64.Hill_Drift_Rate (A (1), A (2)));
      elsif Name = "edelbaum_delta_v" then
         return From (L64.Edelbaum_Delta_V (A (1), A (2), A (3)));
      elsif Name = "edelbaum_start_yaw" then
         return From (L64.Edelbaum_Start_Yaw (A (1), A (2), A (3)));
      elsif Name = "constant_acceleration_time" then
         return From (L64.Constant_Acceleration_Time (A (1), A (2)));
      elsif Name = "oberth_excess_speed" then
         return From (L64.Oberth_Excess_Speed (A (1), A (2), A (3), A (4)));
      elsif Name = "ground_track_shift" then
         return From (L64.Ground_Track_Shift (A (1), A (2)));
      elsif Name = "repeat_ground_track_semi_major_axis" then
         return From (L64.Repeat_Ground_Track_Semi_Major_Axis
                        (Interfaces.Unsigned_32 (A (1)),
                         Interfaces.Unsigned_32 (A (2)), A (3), A (4)));
      end if;
      Assert (False, "unknown function " & Name);
      return (Ok => True, Value => 0.0);
   end Evaluate;

   --  Given the rows of tests/data/relative.tsv, when each function runs,
   --  then the value is within k eps scale of the oracle and an error row
   --  gives the named error.
   procedure Test_Replay (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      File : Ada.Text_IO.File_Type;
      Rows, Failed : Natural := 0;
      F : Fields;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Root & "data/relative.tsv");
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (File);
         begin
            if Line'Length > 0 and then Line (Line'First) /= '#'
              and then Line (Line'First .. Line'First + 7) /= "function"
            then
               Split (Line, F);
               Rows := Rows + 1;
               declare
                  X : constant Outcome := Evaluate (F);
                  Code : constant String := To_String (F (11));
               begin
                  if Code = "-" then
                     if not X.Ok
                       or else abs (X.Value - Num (F, 12))
                               > Num (F, 14) * Eps * Num (F, 13)
                     then
                        Failed := Failed + 1;
                     end if;
                  elsif Code = "!" then
                     if X.Ok or else X.Err.Kind /= Ricemath_Orbit.No_Value then
                        Failed := Failed + 1;
                     end if;
                  elsif X.Ok or else X.Err.Kind /= Ricemath_Orbit.Invalid_Input
                  then
                     Failed := Failed + 1;
                  end if;
               end;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      Assert (Rows = 567, "rows read:" & Natural'Image (Rows));
      Assert (Failed = 0, "failed rows:" & Natural'Image (Failed));
   end Test_Replay;

   --  Given invalid inputs, when the functions run, then the error names the input.
   procedure Test_Errors (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Bad : constant R64.Result := R64.Hill_Drift_Rate (0.0, 1.0);
      Sing : constant R64.Two_Impulse_Result := R64.Cw_Two_Impulse
        ([1.0, 0.0, 0.0], [0.0, 0.0, 0.0], 1.0, 3.141592653589793);
      Zero : constant L64.Result :=
        L64.Repeat_Ground_Track_Semi_Major_Axis (0, 1, 7.0e-5, 398600.0);
   begin
      Assert (not Bad.Ok and then Bad.Err.Kind = Ricemath_Orbit.Invalid_Input,
              "n = 0");
      Assert (not Sing.Ok and then Sing.Err.Kind = Ricemath_Orbit.No_Value,
              "singular flight time");
      Assert (not Zero.Ok
              and then Zero.Err.Kind = Ricemath_Orbit.Invalid_Input,
              "revs = 0");
   end Test_Errors;

   --  Given the fresh rows of entry [1][0] with n t below 1e-2, when
   --  Cw_State_Transition runs, then each value is within k*eps*scale.
   procedure Test_Small_Angle (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Tab   : constant Fixture_Reader.Table :=
        Fixture_Reader.Read (Root & "sverif/generated/fresh_points.tsv");
      Count : Natural := 0;
      Present : Boolean;
   begin
      for Row of Tab.Rows loop
         if Fixture_Reader.Field (Row, 1) = "cw_state_transition"
           and then Fixture_Reader.Field (Row, 2) = "10"
         then
            declare
               N  : constant Long_Float :=
                 Fixture_Reader.Parse (Fixture_Reader.Field (Row, 3), Present);
               Tt : constant Long_Float :=
                 Fixture_Reader.Parse (Fixture_Reader.Field (Row, 4), Present);
               O  : constant Long_Float :=
                 Fixture_Reader.Parse (Fixture_Reader.Field (Row, 13), Present);
               Sc : constant Long_Float :=
                 Fixture_Reader.Parse (Fixture_Reader.Field (Row, 14), Present);
               K  : constant Long_Float :=
                 Fixture_Reader.Parse (Fixture_Reader.Field (Row, 17), Present);
            begin
               if N * Tt < 1.0E-2 then
                  declare
                     M : constant R64.Matrix_Result :=
                       R64.Cw_State_Transition (N, Tt);
                  begin
                     Count := Count + 1;
                     Assert (M.Ok and then abs (M.Value (2, 1) - O) <= K * Eps * Sc,
                             "small angle entry [1][0]");
                  end;
               end if;
            end;
         end if;
      end loop;
      Assert (Count >= 1, "small-angle rows exist");
   end Test_Small_Angle;

   overriding procedure Register_Tests (T : in out Test_Case) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Test_Replay'Access, "relative and low-thrust replay");
      Register_Routine (T, Test_Errors'Access, "relative and low-thrust errors");
      Register_Routine (T, Test_Small_Angle'Access, "small-angle transition entry");
   end Register_Tests;

   overriding function Name (T : Test_Case) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Ricemath_Orbit.Relative, Low_Thrust");
   end Name;

end Ricemath_Orbit_Relative_Tests;
