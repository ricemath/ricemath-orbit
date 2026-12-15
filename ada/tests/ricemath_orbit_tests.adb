with Ada.Directories;
with Ada.Exceptions;
with Ada.Strings.Fixed;
with Ada.Text_IO;
with AUnit.Assertions; use AUnit.Assertions;
with Fixture_Reader;
with Replay;
with Ricemath_Orbit;
with Ricemath_Orbit.Float_Ops;
with Ricemath_Orbit.Types;

package body Ricemath_Orbit_Tests is

   package Float_Types is new Ricemath_Orbit.Types (Float);
   package Long_Types is new Ricemath_Orbit.Types (Long_Float);
   package Ops is new Ricemath_Orbit.Float_Ops (Long_Float);
   package Ops32 is new Ricemath_Orbit.Float_Ops (Float);
   package Echo_Replay is new Replay (Long_Float);

   function Fixture_Path (Name : String) return String is
     (if Ada.Directories.Exists ("tests/fixtures/" & Name)
      then "tests/fixtures/" & Name else "../tests/fixtures/" & Name);

   procedure Test_Version (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Assert (Ricemath_Orbit.Version = "0.1.1", "Version equals Cargo.toml");
   end Test_Version;

   procedure Test_Error_Texts (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Assert
        (Ricemath_Orbit.Display
           (Ricemath_Orbit.Invalid_Input_Error ("e", "must be finite"))
         = "invalid input e: must be finite", "InvalidInput text");
      Assert
        (Ricemath_Orbit.Display (Ricemath_Orbit.No_Value_Error ("x"))
         = "no value: x", "NoValue text");
      Assert
        (Ricemath_Orbit.Display (Ricemath_Orbit.No_Convergence_Error ("x"))
         = "no convergence: x", "NoConvergence text");
   end Test_Error_Texts;

   procedure Test_Types (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      F : constant Float_Types.State := (others => <>);
      L : constant Long_Types.State := (others => <>);
   begin
      Assert (F.R (1) = 0.0 and then L.V (3) = 0.0,
              "default state is zero for both float types");
   end Test_Types;

   procedure Test_Row_Counts (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      --  The counts are those of the Go reader: lines that are not comments, minus the header.
      F64 : constant Fixture_Reader.Table := Fixture_Reader.Read (Fixture_Path ("values.tsv"));
      F32 : constant Fixture_Reader.Table := Fixture_Reader.Read (Fixture_Path ("values_f32.tsv"));
   begin
      Assert (Natural (F64.Rows.Length) = 2791, "values.tsv rows");
      Assert (Natural (F32.Rows.Length) = 2776, "values_f32.tsv rows");
      Assert (Fixture_Reader.Col (F64, "scale") > 0, "column scale");
      Assert (Fixture_Reader.Col (F64, "nothing") = 0, "absent column");
   end Test_Row_Counts;

   procedure Test_Bad_Row (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Name  : constant String := "bad_fixture_test.tsv";
      File  : Ada.Text_IO.File_Type;
      Named : Boolean := False;
   begin
      Ada.Text_IO.Create (File, Ada.Text_IO.Out_File, Name);
      Ada.Text_IO.Put_Line (File, "# comment");
      Ada.Text_IO.Put_Line (File, "function" & ASCII.HT & "b");
      Ada.Text_IO.Put_Line (File, "1" & ASCII.HT & "2");
      Ada.Text_IO.Put_Line (File, "3");
      Ada.Text_IO.Close (File);
      begin
         declare
            Unused : constant Fixture_Reader.Table := Fixture_Reader.Read (Name);
         begin
            null;
         end;
      exception
         when E : Fixture_Reader.Fixture_Error =>
            Named := Ada.Strings.Fixed.Index
              (Ada.Exceptions.Exception_Message (E), "line 4") > 0;
      end;
      Ada.Directories.Delete_File (Name);
      Assert (Named, "the error names the line");
   end Test_Bad_Row;

   procedure Test_Parse (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      P : Boolean;
      V : Long_Float;
   begin
      V := Fixture_Reader.Parse ("1e-09", P);
      Assert (P and then V = 1.0E-9, "exponent without point");
      V := Fixture_Reader.Parse ("-inf", P);
      Assert (P and then V < 0.0 and then not Ops.Is_Finite (V), "minus infinity");
      V := Fixture_Reader.Parse ("nan", P);
      Assert (Ops.Is_NaN (V), "nan");
      V := Fixture_Reader.Parse ("-", P);
      Assert (not P, "dash is no value");
   end Test_Parse;

   function Echo
     (Option, Field : String; Args : Echo_Replay.Real_Vectors.Vector)
      return Echo_Replay.Outcome
   is
      pragma Unreferenced (Option, Field);
   begin
      return (Ok => True, Value => Args.First_Element);
   end Echo;

   procedure Test_Replay (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      R : constant Echo_Replay.Report :=
        Echo_Replay.Run (Fixture_Path ("values.tsv"), "true_from_eccentric", Echo'Access);
   begin
      Assert (R.Rows > 0, "rows replayed");
      Assert (R.Failures > 0, "a wrong function fails some rows");
   end Test_Replay;

   procedure Test_Helpers (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Tol : constant Long_Float := 8.0 * Long_Float'Epsilon;
      function Near (A, B : Long_Float) return Boolean is
        (abs (A - B) <= Tol * (1.0 + abs B));
   begin
      Assert (Ops.Epsilon = 2.0 ** (-52) and then Ops32.Epsilon = 2.0 ** (-23), "epsilon");
      Assert (Near (Ops.Sqrt (2.0), 1.41421356237309505), "sqrt");
      Assert (Near (Ops.Cbrt (-27.0), -3.0), "cbrt");
      Assert (Near (Ops.Hypot (3.0, 4.0), 5.0), "hypot");
      Assert (Near (Ops.Exp (1.0), 2.71828182845904524), "exp");
      Assert (Near (Ops.Expm1 (1.0E-10), 1.00000000005E-10), "expm1 small");
      Assert (Near (Ops.Ln1p (1.0E-10), 9.9999999995E-11), "ln1p small");
      Assert (Near (Ops.Ln (2.0), 0.693147180559945309), "ln");
      Assert (Near (Ops.Atan2 (1.0, 1.0), 0.785398163397448310), "atan2");
      Assert (Near (Ops.Asinh (1.0), 0.881373587019543025), "asinh");
      Assert (Near (Ops.Atanh (0.5), 0.549306144334054846), "atanh");
      Assert (Ops.Round (-2.5) = -3.0 and then Ops.Round (2.5) = 3.0, "round half away");
      Assert (Ops.Copysign (3.0, -0.0) = -3.0, "copysign");
      Assert (Ops.Is_NaN (Ops.Sqrt (-1.0)) and then Ops.Is_NaN (Ops.Ln (-1.0)), "NaN results");
      Assert (Ops.F_Min (Ops.NaN, 1.0) = 1.0 and then Ops.F_Max (Ops.NaN, 1.0) = 1.0,
              "min and max with NaN");
      Assert (not Ops.Is_Finite (Ops.Exp (1000.0)), "exp overflow is infinite");
      Assert (Ops32.Round (Ops32.Cbrt (8.0)) = 2.0, "Float instance");
   end Test_Helpers;

   --  Given the Ada page, when AUnit runs, then its checked example exists.
   procedure Test_Document (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Assert (Ada.Directories.Exists ("docs/ada.md"), "Ada user page exists");
   end Test_Document;

   overriding procedure Register_Tests (T : in out Test_Case) is
   begin
      AUnit.Test_Cases.Registration.Register_Routine (T, Test_Document'Access, "Ada document");
      AUnit.Test_Cases.Registration.Register_Routine (T, Test_Version'Access, "Version");
      AUnit.Test_Cases.Registration.Register_Routine (T, Test_Error_Texts'Access, "Error texts");
      AUnit.Test_Cases.Registration.Register_Routine (T, Test_Types'Access, "Types, Float and Long_Float");
      AUnit.Test_Cases.Registration.Register_Routine (T, Test_Row_Counts'Access, "Fixture row counts");
      AUnit.Test_Cases.Registration.Register_Routine (T, Test_Bad_Row'Access, "Bad row names the line");
      AUnit.Test_Cases.Registration.Register_Routine (T, Test_Parse'Access, "Number parsing");
      AUnit.Test_Cases.Registration.Register_Routine (T, Test_Replay'Access, "Replay helper");
      AUnit.Test_Cases.Registration.Register_Routine (T, Test_Helpers'Access, "Float helpers");
   end Register_Tests;

   overriding function Name (T : Test_Case) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Ricemath_Orbit");
   end Name;

end Ricemath_Orbit_Tests;
