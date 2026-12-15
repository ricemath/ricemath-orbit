with Ada.Characters.Latin_1;
with Ada.Strings.Fixed;
with Ada.Text_IO;
with Ricemath_Orbit.Float_Ops;

package body Fixture_Reader is
   use Ada.Strings.Unbounded;
   use type Ada.Containers.Count_Type;

   package Ops is new Ricemath_Orbit.Float_Ops (Long_Float);

   function Split (Line : String) return Field_Vectors.Vector is
      Result : Field_Vectors.Vector;
      Start  : Positive := Line'First;
   begin
      for I in Line'Range loop
         if Line (I) = Ada.Characters.Latin_1.HT then
            Result.Append (To_Unbounded_String (Line (Start .. I - 1)));
            Start := I + 1;
         end if;
      end loop;
      Result.Append (To_Unbounded_String (Line (Start .. Line'Last)));
      return Result;
   end Split;

   function Read (Path : String) return Table is
      File        : Ada.Text_IO.File_Type;
      Result      : Table;
      Number      : Natural := 0;
      Have_Header : Boolean := False;
   begin
      begin
         Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
      exception
         when Ada.Text_IO.Name_Error | Ada.Text_IO.Use_Error =>
            raise Fixture_Error with "fixture " & Path & ": cannot open";
      end;
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (File);
         begin
            Number := Number + 1;
            if Line'Length > 0 and then Line (Line'First) = '#' then
               null;
            elsif not Have_Header and then Field (Split (Line), 1) = "function"
            then
               Result.Columns := Split (Line);
               Have_Header := True;
            elsif not Have_Header then
               --  A data file of tests/data/ has no header line: the columns
               --  are function, variant, a1 .. an, error, o, scale, k, x.
               declare
                  Fields : constant Field_Vectors.Vector := Split (Line);
                  Args   : constant Integer := Integer (Fields.Length) - 7;
               begin
                  Result.Columns.Append (To_Unbounded_String ("function"));
                  Result.Columns.Append (To_Unbounded_String ("variant"));
                  for I in 1 .. Args loop
                     Result.Columns.Append (To_Unbounded_String
                       ("a" & Ada.Strings.Fixed.Trim
                          (Integer'Image (I), Ada.Strings.Left)));
                  end loop;
                  Result.Columns.Append (To_Unbounded_String ("error"));
                  Result.Columns.Append (To_Unbounded_String ("o"));
                  Result.Columns.Append (To_Unbounded_String ("scale"));
                  Result.Columns.Append (To_Unbounded_String ("k"));
                  Result.Columns.Append (To_Unbounded_String ("x"));
                  Have_Header := True;
                  Result.Rows.Append (Fields);
               end;
            else
               declare
                  Fields : constant Field_Vectors.Vector := Split (Line);
               begin
                  if Fields.Length /= Result.Columns.Length then
                     Ada.Text_IO.Close (File);
                     raise Fixture_Error with
                       "fixture " & Path & " line"
                       & Natural'Image (Number) & ": got"
                       & Ada.Containers.Count_Type'Image (Fields.Length)
                       & " fields, want"
                       & Ada.Containers.Count_Type'Image (Result.Columns.Length);
                  end if;
                  Result.Rows.Append (Fields);
               end;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      if not Have_Header then
         raise Fixture_Error with "fixture " & Path & ": missing header";
      end if;
      return Result;
   end Read;

   function Col (T : Table; Name : String) return Natural is
   begin
      for I in 1 .. Natural (T.Columns.Length) loop
         if To_String (T.Columns (I)) = Name then
            return I;
         end if;
      end loop;
      return 0;
   end Col;

   function Field (Row : Field_Vectors.Vector; Index : Positive) return String is
     (To_String (Row (Index)));

   function Parse (Text : String; Present : out Boolean) return Long_Float is
   begin
      Present := Text /= "-";
      if not Present then
         return 0.0;
      elsif Text = "nan" then
         return Ops.NaN;
      elsif Text = "inf" or else Text = "+inf" then
         return Ops.Infinity;
      elsif Text = "-inf" then
         return -Ops.Infinity;
      end if;
      declare
         Exp_At : constant Natural := Ada.Strings.Fixed.Index (Text, "e");
         Point  : constant Natural := Ada.Strings.Fixed.Index (Text, ".");
      begin
         --  Ada needs a point in a real literal: "1e-09" becomes "1.0e-09".
         if Point = 0 and then Exp_At > 0 then
            return Long_Float'Value
              (Text (Text'First .. Exp_At - 1) & ".0" & Text (Exp_At .. Text'Last));
         elsif Point = 0 then
            return Long_Float'Value (Text & ".0");
         end if;
         return Long_Float'Value (Text);
      end;
   end Parse;

end Fixture_Reader;
