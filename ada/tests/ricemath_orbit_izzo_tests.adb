with Ada.Directories, Ada.Strings.Fixed;
with AUnit.Assertions; use AUnit.Assertions;
with Fixture_Reader; use Fixture_Reader;
with Replay;
with Ricemath_Orbit, Ricemath_Orbit.Types, Ricemath_Orbit.Vector;
with Ricemath_Orbit.Lambert, Ricemath_Orbit.Lambert_Izzo;

package body Ricemath_Orbit_Izzo_Tests is
   use Ricemath_Orbit;

   generic
      type Real is digits <>;
   package Checks is
      procedure Fixtures (Path : String);
      procedure Properties;
   end Checks;

   package body Checks is
      package Ty is new Ricemath_Orbit.Types (Real);
      package V is new Ricemath_Orbit.Vector (Real, Ty);
      package U is new Ricemath_Orbit.Lambert (Real, Ty);
      package Z is new Ricemath_Orbit.Lambert_Izzo (Real, Ty);
      package R is new Replay (Real);

      function Vec (S : String) return Ty.Vector is
         A : Ty.Vector; Start : Positive := S'First; J : Positive := 1;
         Present : Boolean;
      begin
         for I in S'Range loop
            if S (I) = ',' then
               A (J) := Real (Parse (S (Start .. I - 1), Present));
               J := J + 1; Start := I + 1;
            end if;
         end loop;
         A (J) := Real (Parse (S (Start .. S'Last), Present));
         return A;
      end Vec;

      function Pick (X : Ty.Lambert; F : String) return Real is
        (if F = "v1_x" then X.V1 (1) elsif F = "v1_y" then X.V1 (2)
         elsif F = "v1_z" then X.V1 (3) elsif F = "v2_x" then X.V2 (1)
         elsif F = "v2_y" then X.V2 (2) else X.V2 (3));

      --  Given every generated row, when the Ada solver runs, then the O and
      --  X bounds and the error kind agree.
      procedure Fixtures (Path : String) is
         Tab : constant Table := Read (Path);
         Report : R.Report;
         Present : Boolean;
      begin
         for Row of Tab.Rows loop
            declare
               F : constant String := Field (Row, 1);
               Variant : constant String := Field (Row, 2);
               A : constant Ty.Vector := Vec (Field (Row, 3));
               B : constant Ty.Vector := Vec (Field (Row, 4));
               Tof : constant Real := Real (Parse (Field (Row, 5), Present));
               Mu : constant Real := Real (Parse (Field (Row, 6), Present));
               D : constant Ty.Direction :=
                 (if Field (Row, 7) = "prograde" then Ty.Prograde
                  else Ty.Retrograde);
               --  Branch 0 is the low universal side: the larger Izzo x.
               X : constant Z.Lambert_Result :=
                 (if F = "lambert_izzo" then
                    Z.Lambert_Izzo (A, B, Tof, Mu, D)
                  else Z.Lambert_Izzo_Multi
                    (A, B, Tof, Mu, D,
                     Z.Revolution_Count'Value (Field (Row, 8)),
                     Field (Row, 9) = "0"));
               Slash : constant Natural :=
                 Ada.Strings.Fixed.Index (Variant, "/");
               Got : constant R.Outcome :=
                 (if X.Ok then
                    (True, Pick (X.Value,
                                 Variant (Slash + 1 .. Variant'Last)))
                  else (False, X.Err));
            begin
               Report.Rows := Report.Rows + 1;
               if Field (Row, 10) /= "-" then
                  Report.Error_Rows := Report.Error_Rows + 1;
                  Assert (R.Check_Error (Field (Row, 10), Got), F & " error");
               else
                  Assert (Got.Ok, F & " unexpected error");
                  R.Check_Value (Report, Row, Tab, Got.Value);
               end if;
            end;
         end loop;
         Assert (Report.Failures = 0, Report.First_Failure);
         Assert (Report.Rows = 1080 and Report.Error_Rows = 72, "izzo counts");
      end Fixtures;

      --  Given the same geometries, when the Izzo and universal solvers run,
      --  then velocities agree and invalid inputs give the Rust errors.
      procedure Properties is
         Tol : constant Real :=
           (if Real'Digits <= 6 then 1.0E-3 else 1.0E-8);
         A : constant Ty.Vector := [1.0, 0.0, 0.0];
         B : constant Ty.Vector := [-0.4, 0.8, 0.2];
         function Close (P, Q : Ty.Vector) return Boolean is
           (V.Norm (V.Sub (P, Q)) <= Tol * (1.0 + V.Norm (Q)));
         procedure Invalid (X : Z.Lambert_Result; Name : String) is
         begin
            Assert (not X.Ok and then X.Err.Kind = Invalid_Input
                    and then Image (X.Err.Name) = Name, "invalid " & Name);
         end Invalid;
         procedure No_Value_Of (X : Z.Lambert_Result; What : String) is
         begin
            Assert (not X.Ok and then X.Err.Kind = No_Value, What);
         end No_Value_Of;
      begin
         for D in Ty.Direction loop
            for Tof_10 in 1 .. 3 loop
               declare
                  Tof : constant Real := Real (Tof_10) * 2.0;
                  X : constant Z.Lambert_Result :=
                    Z.Lambert_Izzo (A, B, Tof, 1.0, D);
                  Y : constant U.Lambert_Result :=
                    U.Lambert (A, B, Tof, 1.0, D);
               begin
                  Assert (X.Ok and then Y.Ok
                          and then Close (X.Value.V1, Y.Value.V1)
                          and then Close (X.Value.V2, Y.Value.V2),
                          "zero revolutions agree");
               end;
            end loop;
            for Right in Boolean loop
               declare
                  X : constant Z.Lambert_Result :=
                    Z.Lambert_Izzo_Multi (A, B, 20.0, 1.0, D, 1, Right);
                  Y : constant U.Lambert_Result :=
                    U.Lambert_Multi (A, B, 20.0, 1.0, D, 1, not Right);
               begin
                  Assert (X.Ok and then Y.Ok
                          and then Close (X.Value.V1, Y.Value.V1),
                          "one revolution agrees");
               end;
            end loop;
         end loop;
         Invalid (Z.Lambert_Izzo ([0.0, 0.0, 0.0], B, 1.0, 1.0, Ty.Prograde),
                  "r1");
         Invalid (Z.Lambert_Izzo (A, [0.0, 0.0, 0.0], 0.0, 0.0, Ty.Prograde),
                  "r2");
         Invalid (Z.Lambert_Izzo (A, B, -1.0, 0.0, Ty.Prograde), "tof");
         Invalid (Z.Lambert_Izzo (A, B, 1.0, 0.0, Ty.Prograde), "mu");
         Invalid (Z.Lambert_Izzo_Multi (A, B, 5.0, 1.0, Ty.Prograde,
                                        70_000, False), "revs");
         No_Value_Of (Z.Lambert_Izzo (A, [-2.0, 0.0, 0.0], 1.0, 1.0,
                                      Ty.Prograde), "collinear");
         No_Value_Of (Z.Lambert_Izzo_Multi (A, B, 0.5, 1.0, Ty.Prograde,
                                            2, False), "below minimum");
      end Properties;
   end Checks;

   package C64 is new Checks (Long_Float);
   package C32 is new Checks (Float);

   procedure Test_All (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Root : constant String :=
        (if Ada.Directories.Exists ("tests/fixtures/values.tsv")
         then "tests/" else "../tests/");
   begin
      C64.Fixtures (Root & "data/lambert_izzo.tsv");
      C64.Properties;
      C32.Properties;
   end Test_All;

   overriding procedure Register_Tests (T : in out Test_Case) is
   begin
      AUnit.Test_Cases.Registration.Register_Routine
        (T, Test_All'Access, "Izzo fixtures and properties");
   end Register_Tests;

   overriding function Name (T : Test_Case) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Lambert Izzo");
   end Name;
end Ricemath_Orbit_Izzo_Tests;
