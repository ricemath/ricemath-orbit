with Ada.Directories;
with AUnit.Assertions; use AUnit.Assertions;
with Fixture_Reader; use Fixture_Reader;
with Ricemath_Orbit.Types;
with Ricemath_Orbit.Stumpff;
with Ricemath_Orbit.Propagate;
with Ricemath_Orbit.Three_Body;
with Ricemath_Orbit.Covariance;

package body Ricemath_Orbit_Three_Body_Tests is

   package Ty is new Ricemath_Orbit.Types (Long_Float);
   package St is new Ricemath_Orbit.Stumpff (Long_Float);
   package Pr is new Ricemath_Orbit.Propagate (Long_Float, Ty);
   package Tb is new Ricemath_Orbit.Three_Body (Long_Float, Ty);
   package Cv is new Ricemath_Orbit.Covariance (Long_Float, Ty, Pr, St);
   use type Ricemath_Orbit.Error_Kind;

   Eps : constant Long_Float := 2.0 ** (-52);

   function Root return String is
     (if Ada.Directories.Exists ("tests/data/three_body.tsv")
      then "tests/" else "../tests/");

   function Sample return Cv.Matrix6 is
      P : Cv.Matrix6 := [others => [others => 0.0]];
   begin
      P (1, 1) := 1.0E-6;
      P (2, 2) := 2.0E-6;
      P (3, 3) := 1.5E-6;
      P (4, 4) := 1.0E-12;
      P (5, 5) := 3.0E-12;
      P (6, 6) := 2.0E-12;
      P (1, 4) := 3.0E-10;
      P (4, 1) := 3.0E-10;
      P (2, 5) := -5.0E-10;
      P (5, 2) := -5.0E-10;
      return P;
   end Sample;

   function Digit (S : String; K : Positive) return Natural is
     (if S'Length >= K and then S (S'First + K - 1) in '0' .. '9'
      then Character'Pos (S (S'First + K - 1)) - 48 else 0);

   function Pick (P : Tb.Points; K : Positive) return Ty.Vector is
     (case K is
         when 1 => P.L1, when 2 => P.L2, when 3 => P.L3, when 4 => P.L4,
         when others => P.L5);

   --  Given the oracle file, when every row is replayed, then each value is
   --  within 64 eps times the scale of the row.
   procedure Test_Replay (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Tab : constant Table := Read (Root & "data/three_body.tsv");
      Rows : Natural := 0;
   begin
      for Row of Tab.Rows loop
         declare
            Name : constant String := Field (Row, 1);
            Var : constant String := Field (Row, 2);
            A : array (1 .. 8) of Long_Float := [others => 0.0];
            Present, Seen : Boolean;
            Oracle, Scale, Got, Unit : Long_Float;
            S : Ty.State;
            Idx0 : constant Natural := Digit (Var, 1);
            Idx1 : constant Natural := Digit (Var, 2);
            Idx2 : constant Natural := Digit (Var, 2);
            Row_I : constant Natural := Digit (Var, 1);
            Ok : Boolean := True;
         begin
            for I in 1 .. 8 loop
               declare
                  V : constant Long_Float :=
                    Parse (Field (Row, I + 2), Present);
               begin
                  if Present then
                     A (I) := V;
                  end if;
               end;
            end loop;
            Oracle := Parse (Field (Row, 11), Seen);
            Scale := Parse (Field (Row, 12), Seen);
            Unit := Long_Float'Max (abs Oracle, 1.0);
            S := (R => [A (1), A (2), A (3)], V => [A (4), A (5), A (6)]);
            Got := 0.0;
            if Name = "lagrange_points" then
               declare
                  Z : constant Tb.Points_Result := Tb.Lagrange_Points (A (1));
               begin
                  Ok := Z.Ok;
                  if Ok then
                     Got := Pick (Z.Value, Idx1) (1);
                  end if;
               end;
            elsif Name = "jacobi_constant" then
               declare
                  Z : Tb.Result;
               begin
                  if Var (Var'First) = 'L' then
                     Z := Tb.Jacobi_Constant
                       (Pick (Tb.Lagrange_Points (A (1)).Value, Idx1),
                        [0.0, 0.0, 0.0], A (1));
                  else
                     Z := Tb.Jacobi_Constant (S.R, S.V, A (7));
                  end if;
                  Ok := Z.Ok;
                  if Ok then
                     Got := Z.Value;
                  end if;
               end;
            elsif Name = "cr3bp_acceleration" then
               declare
                  Z : constant Tb.Vector_Result :=
                    Tb.Cr3bp_Acceleration (S.R, S.V, A (7));
               begin
                  Ok := Z.Ok;
                  if Ok then
                     Got := Z.Value (Idx0 + 1);
                  end if;
               end;
            elsif Name = "state_transition_matrix" then
               declare
                  Z : constant Cv.Matrix_Result :=
                    Cv.State_Transition_Matrix (S, A (7), A (8));
               begin
                  Ok := Z.Ok;
                  if Ok then
                     Got := Z.Value (Row_I + 1, Idx2 + 1);
                  end if;
                  Unit := Scale;
               end;
            elsif Name = "cr3bp_mass_ratio" then
               declare
                  Z : constant Tb.Result := Tb.Cr3bp_Mass_Ratio (A (1), A (2));
               begin
                  Ok := Z.Ok;
                  Got := (if Ok then Z.Value else 0.0);
                  Unit := abs Oracle;
               end;
            elsif Name = "cr3bp_angular_rate" then
               declare
                  Z : constant Tb.Result :=
                    Tb.Cr3bp_Angular_Rate (A (1), A (2));
               begin
                  Ok := Z.Ok;
                  Got := (if Ok then Z.Value else 0.0);
                  Unit := abs Oracle;
               end;
            elsif Name = "cr3bp_to_si" or else Name = "cr3bp_from_si" then
               declare
                  Z : constant Tb.State_Result :=
                    (if Name = "cr3bp_to_si"
                     then Tb.Cr3bp_To_Si (S, A (7), A (8))
                     else Tb.Cr3bp_From_Si (S, A (7), A (8)));
                  K : constant Positive := Idx0 + 1;
               begin
                  Ok := Z.Ok;
                  if Ok then
                     Got := (if K <= 3 then Z.Value.R (K)
                             else Z.Value.V (K - 3));
                  end if;
                  Unit := abs Oracle;
               end;
            elsif Name = "cr3bp_time_to_si" then
               declare
                  Z : constant Tb.Result := Tb.Cr3bp_Time_To_Si (A (1), A (2));
               begin
                  Ok := Z.Ok;
                  Got := (if Ok then Z.Value else 0.0);
                  Unit := abs Oracle;
               end;
            elsif Name = "cr3bp_time_from_si" then
               declare
                  Z : constant Tb.Result :=
                    Tb.Cr3bp_Time_From_Si (A (1), A (2));
               begin
                  Ok := Z.Ok;
                  Got := (if Ok then Z.Value else 0.0);
                  Unit := abs Oracle;
               end;
            else
               declare
                  Z : constant Cv.Matrix_Result :=
                    (if Name = "propagate_covariance"
                     then Cv.Propagate_Covariance (S, Sample, A (7), A (8))
                     else Cv.Propagate_Covariance_With_Noise
                       (S, Sample, Sample, A (7), A (8)));
               begin
                  Ok := Z.Ok;
                  if Ok then
                     Got := Z.Value (Row_I + 1, Idx2 + 1);
                  end if;
                  Unit := Scale;
               end;
            end if;
            Assert (Ok, Name & " " & Var & " returned an error");
            Assert (abs (Got - Oracle) <= 64.0 * Eps * Unit,
                    Name & " " & Var & " outside the bound");
            Rows := Rows + 1;
         end;
      end loop;
      Assert (Rows > 500, "row count");
   end Test_Replay;

   --  Given invalid inputs, when each function is called, then the error is
   --  Invalid_Input and names the argument.
   procedure Test_Invalid (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      S : constant Ty.State := (R => [1.0, 0.0, 0.0], V => [0.0, 1.0, 0.0]);
      Neg : Cv.Matrix6 := Sample;
      Z : constant Tb.Points_Result := Tb.Lagrange_Points (0.6);
      Q : constant Tb.Result := Tb.Cr3bp_Mass_Ratio (1.0, 2.0);
      C : Cv.Matrix_Result;
   begin
      Assert (not Z.Ok and then Z.Err.Kind = Ricemath_Orbit.Invalid_Input,
              "m above 1/2");
      Assert (not Q.Ok and then Q.Err.Kind = Ricemath_Orbit.Invalid_Input,
              "m2 above m1");
      Neg (1, 1) := -1.0;
      C := Cv.Propagate_Covariance (S, Neg, 1.0, 1.0);
      Assert (not C.Ok and then C.Err.Kind = Ricemath_Orbit.Invalid_Input,
              "negative diagonal");
      C := Cv.State_Transition_Matrix
        ((R => [0.0, 0.0, 0.0], V => S.V), 1.0, 1.0);
      Assert (not C.Ok and then C.Err.Kind = Ricemath_Orbit.Invalid_Input,
              "zero position");
   end Test_Invalid;

   overriding procedure Register_Tests (T : in out Test_Case) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Test_Replay'Access, "three-body oracle replay");
      Register_Routine (T, Test_Invalid'Access, "three-body invalid input");
   end Register_Tests;

   overriding function Name (T : Test_Case) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Three-body and covariance");
   end Name;

end Ricemath_Orbit_Three_Body_Tests;
