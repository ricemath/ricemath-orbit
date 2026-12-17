with Ada.Directories;
with Ada.Exceptions;
with Ada.Strings.Fixed;
with Ada.Strings.Unbounded;
with Orbit_Example;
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

   function Read_Text (Path : String) return String is
      use Ada.Strings.Unbounded;
      F : Ada.Text_IO.File_Type;
      S : Unbounded_String;
   begin
      Ada.Text_IO.Open (F, Ada.Text_IO.In_File, Path);
      while not Ada.Text_IO.End_Of_File (F) loop
         Append (S, Ada.Text_IO.Get_Line (F) & ASCII.LF);
      end loop;
      Ada.Text_IO.Close (F);
      return To_String (S);
   end Read_Text;

   function Block (Page, Marker, Fence : String) return String is
      use Ada.Strings.Fixed;
      M : constant Natural := Index (Page, Marker);
      First, Last : Natural;
   begin
      Assert (M > 0, "missing document marker " & Marker);
      First := Index (Page, Fence & ASCII.LF, M) + Fence'Length + 1;
      Last := Index (Page, "```", First);
      Assert (Last > First, "missing fenced block " & Marker);
      return Page (First .. Last - 1);
   end Block;

   function Difference (Expected, Actual, Label : String) return String is
      Line : Positive := 1;
   begin
      for I in 1 .. Natural'Min (Expected'Length, Actual'Length) loop
         if Expected (Expected'First + I - 1) /= Actual (Actual'First + I - 1) then
            return Label & " line" & Line'Image;
         end if;
         if Expected (Expected'First + I - 1) = ASCII.LF then
            Line := Line + 1;
         end if;
      end loop;
      return (if Expected'Length = Actual'Length then "" else Label & " line" & Line'Image);
   end Difference;

   procedure Equal_Lines (Expected, Actual, Label : String) is
      Message : constant String := Difference (Expected, Actual, Label);
   begin
      Assert (Message = "", Message);
   end Equal_Lines;

   --  Given a changed document line, comparison reports its relative line.
   procedure Test_Line_Diagnostic (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Assert (Difference ("ok" & ASCII.LF & "bad", "ok" & ASCII.LF & "new", "output")
              = "output line 2", "a changed output line names line 2");
      Assert (Difference ("ok", "ok" & ASCII.LF, "output") = "output line 1",
              "an extra newline names the line");
   end Test_Line_Diagnostic;

   --  Given the page, running its program preserves both source and output.
   procedure Test_Document (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Page : constant String := Read_Text ("docs/ada.md");
      F : Ada.Text_IO.File_Type;
      Path : constant String := "target/ada/document-output.txt";
   begin
      Equal_Lines (Read_Text ("ada/examples/orbit_example.adb"),
                   Block (Page, "<!-- example-source -->", "```ada"), "example source");
      Ada.Text_IO.Create (F, Ada.Text_IO.Out_File, Path);
      Ada.Text_IO.Set_Output (F);
      Orbit_Example;
      Ada.Text_IO.Set_Output (Ada.Text_IO.Standard_Output);
      Ada.Text_IO.Close (F);
      Equal_Lines (Read_Text (Path),
                   Block (Page, "<!-- example-output -->", "```text"), "example output");
   exception
      when others =>
         Ada.Text_IO.Set_Output (Ada.Text_IO.Standard_Output);
         if Ada.Text_IO.Is_Open (F) then
            Ada.Text_IO.Close (F);
         end if;
         raise;
   end Test_Document;

   --  Given public Ada specs, every declared function has a complete section.
   procedure Test_Doc_Coverage (T : in out AUnit.Test_Cases.Test_Case'Class) is
      use Ada.Directories;
      use Ada.Strings.Fixed;
      pragma Unreferenced (T);
      Search : Search_Type;
      Entry_Info : Directory_Entry_Type;
      Page : constant String := Read_Text ("docs/ada.md");
      Count : Natural := 0;
      Labels : constant array (1 .. 6) of String (1 .. 7) :=
        ["Call   ", "Inputs ", "Units  ", "Result ", "Errors ", "Example"];
   begin
      Start_Search (Search, "ada/src", "*.ads", [Ordinary_File => True, others => False]);
      while More_Entries (Search) loop
         Get_Next_Entry (Search, Entry_Info);
         declare
            Source : constant String := Read_Text (Full_Name (Entry_Info));
            Pos : Natural := Index (Source, "   function ");
         begin
            while Pos > 0 loop
               declare
                  First : constant Positive := Pos + 12;
                  Last : Positive := First;
                  Start, Stop : Natural;
               begin
                  while Source (Last) /= ' ' and then Source (Last) /= ASCII.LF loop
                     Last := Last + 1;
                  end loop;
                  Start := Index (Page, "### " & Source (First .. Last - 1) & ASCII.LF);
                  Assert (Start > 0, "missing section " & Source (First .. Last - 1));
                  Stop := Index (Page, "### ", Start + 4);
                  if Stop = 0 then
                     Stop := Page'Last;
                  end if;
                  declare
                     Body_Text : constant String := Page (Start .. Stop - 1);
                  begin
                     for Label of Labels loop
                        Assert (Index (Body_Text, "**" & Trim (Label, Ada.Strings.Both)
                                       & ":**") > 0,
                                Source (First .. Last - 1) & ": missing " & Label);
                     end loop;
                  end;
                  Count := Count + 1;
                  Pos := Index (Source, "   function ", Last);
               end;
            end loop;
         end;
      end loop;
      End_Search (Search);
      Assert (Count > 80, "public declarations were checked");
   end Test_Doc_Coverage;

   overriding procedure Register_Tests (T : in out Test_Case) is
   begin
      AUnit.Test_Cases.Registration.Register_Routine (T, Test_Document'Access, "Ada document");
      AUnit.Test_Cases.Registration.Register_Routine (T, Test_Doc_Coverage'Access, "Ada coverage");
      AUnit.Test_Cases.Registration.Register_Routine (T, Test_Line_Diagnostic'Access, "Ada line diagnostic");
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
