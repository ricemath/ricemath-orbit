with Ada.Text_IO;
with AUnit.Assertions; use AUnit.Assertions;
with Fixture_Reader; use Fixture_Reader;
with Ricemath_Orbit.Tle;
with Ricemath_Orbit.Sgp4; use Ricemath_Orbit.Sgp4;
package body Ricemath_Orbit_Sgp4_Tests is
   function Sample return Ricemath_Orbit.Tle.Element_Set is
      R : constant Ricemath_Orbit.Tle.Tle_Result := Ricemath_Orbit.Tle.Parse_Tle
        ("1 00005U 58002B   00179.78495062  .00000023  00000-0  28098-4 0  4753",
         "2 00005  34.2682 348.7242 1859667 331.7664  19.3264 10.82419157413667");
   begin
      return R.Value;
   end Sample;

   --  Given the published near-Earth vectors, when propagated, then TEME matches at the Rust bound.
   procedure Reference (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      File : Ada.Text_IO.File_Type;
      Count : Natural := 0;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, "tests/data/sgp4.tsv");
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (File);
         begin
            if Line'Length > 0 and then Line (Line'First) /= '#' then
               declare
                  F : constant Field_Vectors.Vector := Split (Line);
                  X : Ricemath_Orbit.Tle.Element_Set := Sample;
               begin
                  if Field (F, 1) = "sgp4_propagate" then
                     X.Satnum := Natural'Value (Field (F, 3));
                     X.Inclination := Long_Float'Value (Field (F, 4));
                     X.Raan := Long_Float'Value (Field (F, 5));
                     X.Eccentricity := Long_Float'Value (Field (F, 6)) * 1.0E-7;
                     X.Arg_Perigee := Long_Float'Value (Field (F, 7));
                     X.Mean_Anomaly := Long_Float'Value (Field (F, 8));
                     X.Mean_Motion := Long_Float'Value (Field (F, 9));
                     X.Bstar := Long_Float'Value (Field (F, 10));
                     declare
                        I : constant Init_Result := Sgp4_Init (X);
                     begin
                        Assert (I.Ok, "init");
                        declare
                           S : constant State_Result :=
                             Sgp4_Propagate (I.Value, Long_Float'Value (Field (F, 11)));
                        begin
                           Assert (S.Ok, "propagate " & Field (F, 3) & " " & Field (F, 11));
                           for K in 1 .. 3 loop
                              Assert (abs (S.Value.R (K) - Long_Float'Value (Field (F, 11 + K)))
                                      <= Long_Float'Value (Field (F, 18)), "position");
                              Assert (abs (S.Value.V (K) - Long_Float'Value (Field (F, 14 + K)))
                                      <= Long_Float'Value (Field (F, 19)), "velocity");
                           end loop;
                        end;
                     end;
                     Count := Count + 1;
                  end if;
               end;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      Assert (Count > 100, "vector count");
   end Reference;

   --  Given invalid input, when initialized or propagated, then the named error is returned.
   procedure Errors (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      X : Ricemath_Orbit.Tle.Element_Set := Sample;
      Bad_E : constant array (1 .. 2) of Long_Float := [-0.1, 1.0];
   begin
      for E of Bad_E loop
         X.Eccentricity := E;
         Assert (not Sgp4_Init (X).Ok and then Sgp4_Init (X).Err = Eccentricity_Out_Of_Range,
                 "eccentricity");
      end loop;
      X := Sample;
      X.Mean_Motion := -1.0;
      Assert (Sgp4_Init (X).Err = Negative_Mean_Motion, "mean motion");
      X.Mean_Motion := 1.0;
      Assert (Sgp4_Init (X).Err = Deep_Space_Not_Supported, "deep space");
      X := Sample;
      X.Inclination := 181.0;
      Assert (Sgp4_Init (X).Err = Invalid_Input_Value, "inclination");
      declare
         Good : constant Init_Result := Sgp4_Init (Sample);
         Present : Boolean;
         Inf : constant Long_Float := Parse ("inf", Present);
         Bad : constant State_Result := Sgp4_Propagate (Good.Value, Inf);
      begin
         Assert (Good.Ok and then not Bad.Ok and then Bad.Err = Invalid_Input_Value, "time");
      end;
      X := Sample;
      X.Mean_Motion := 20.0;
      X.Eccentricity := 0.0;
      declare
         M : constant Init_Result := Sgp4_Init (X);
      begin
         Assert (M.Ok and then Sgp4_Propagate (M.Value, 0.0).Err = Decayed_Satellite, "decay");
      end;
   end Errors;

   overriding procedure Register_Tests (T : in out Test_Case) is
   begin
      AUnit.Test_Cases.Registration.Register_Routine (T, Reference'Access, "SGP4 reference");
      AUnit.Test_Cases.Registration.Register_Routine (T, Errors'Access, "SGP4 errors");
   end Register_Tests;
   overriding function Name (T : Test_Case) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("SGP4 native port");
   end Name;
end Ricemath_Orbit_Sgp4_Tests;
