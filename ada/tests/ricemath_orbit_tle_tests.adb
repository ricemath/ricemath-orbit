with Ada.Text_IO;
with AUnit.Assertions; use AUnit.Assertions;
with Fixture_Reader; use Fixture_Reader;
with Ricemath_Orbit.Tle; use Ricemath_Orbit.Tle;
package body Ricemath_Orbit_Tle_Tests is
   --  Given generated text, when the native parser runs, then values and named errors agree.
   procedure Reference (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      File : Ada.Text_IO.File_Type;
      Ok, Bad, Sums : Natural := 0;
      type Values is array (Positive range <>) of Long_Float;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, "tests/data/tle.tsv");
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (File);
         begin
            if Line'Length > 0 and then Line (Line'First) /= '#' then
               declare
                  F : constant Field_Vectors.Vector := Split (Line);
               begin
                  if Field (F, 1) = "tle_checksum" then
                     Assert (Tle_Checksum (Field (F, 3)) = Natural'Value (Field (F, 4)), "checksum");
                     Sums := Sums + 1;
                  else
                     declare
                        R : constant Tle_Result := Parse_Tle (Field (F, 3), Field (F, 4));
                     begin
                        if Field (F, 2) /= "-" then
                           Assert (not R.Ok, "expected error");
                           Assert (Ricemath_Orbit.Image (R.Err.Name) = Field (F, 2), "error field");
                           Bad := Bad + 1;
                        else
                           Assert (R.Ok, "parse success");
                           declare
                              X : constant Element_Set := R.Value;
                              V : constant Values := [Long_Float (X.Satnum), Long_Float (X.Epoch_Year),
                                X.Epoch_Day, X.Ndot, X.Nddot, X.Bstar, X.Eccentricity, X.Inclination,
                                X.Raan, X.Arg_Perigee, X.Mean_Anomaly, X.Mean_Motion,
                                Long_Float (X.Rev_Number), Long_Float (X.Element_Number)];
                           begin
                              for J in V'Range loop
                                 declare
                                    Want : constant Long_Float := Long_Float'Value (Field (F, J + 4));
                                 begin
                                    Assert (abs (V (J) - Want) <= 2.3E-16 * abs Want, "reference field");
                                 end;
                              end loop;
                              Assert (X.Designator = Field (F, 3) (10 .. 17), "designator");
                           end;
                           Ok := Ok + 1;
                        end if;
                     end;
                  end if;
               end;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      Assert (Ok = 80 and Bad = 26 and Sums = 40, "row counts");
      Assert (Tle_Checksum ("1 -5-") = 8, "example");
      Assert (not Parse_Tle ("1", "2").Ok, "invalid text");
      declare
         A : constant String := "1 00005U 58002B   00179.78495062  .00000023  00000-0  28098-4 0  473";
         B : constant String := "2 00005  34.2682 348.7242 1859667 331.7664  19.3264 10.82419157 4130";
         function Complete (Body_Text : String) return String is
           (Body_Text & Character'Val (Character'Pos ('0') + Tle_Checksum (Body_Text)));
         R : constant Tle_Result := Parse_Tle (Complete (A), Complete (B));
         Tabbed : String := A;
      begin
         Assert (R.Ok and then R.Value.Satnum = 5 and then R.Value.Epoch_Year = 2000,
                 "page example");
         Assert (Parse_Tle (Complete (A) & ASCII.CR & ASCII.LF,
                           Complete (B) & ASCII.LF).Ok, "line endings");
         Tabbed (34) := ASCII.HT;
         Assert (Parse_Tle (Complete (Tabbed), Complete (B)).Ok,
                 "Rust trims ASCII whitespace in decimal fields");
      end;
   end Reference;
   overriding procedure Register_Tests (T : in out Test_Case) is
   begin
      AUnit.Test_Cases.Registration.Register_Routine (T, Reference'Access, "TLE reference and examples");
   end Register_Tests;
   overriding function Name (T : Test_Case) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("TLE native port");
   end Name;
end Ricemath_Orbit_Tle_Tests;
