--  Reader for the tab-separated fixture files of tests/fixtures/ (test code).
--  Lines that start with "#" are comments. The first other line holds the
--  column names. A dash field means "no value". The numbers "nan", "inf" and
--  "-inf" are read as the special float values.
with Ada.Containers.Vectors;
with Ada.Strings.Unbounded;

package Fixture_Reader is

   Fixture_Error : exception;
   --  The message names the file and the line.

   package Field_Vectors is new Ada.Containers.Vectors
     (Positive, Ada.Strings.Unbounded.Unbounded_String,
      Ada.Strings.Unbounded."=");

   package Row_Vectors is new Ada.Containers.Vectors
     (Positive, Field_Vectors.Vector, Field_Vectors."=");

   type Table is record
      Columns : Field_Vectors.Vector;
      Rows    : Row_Vectors.Vector;
   end record;

   function Read (Path : String) return Table;
   --  Raises Fixture_Error for a row with a wrong field count or a missing header.

   function Split (Line : String) return Field_Vectors.Vector;

   function Col (T : Table; Name : String) return Natural;
   --  The column index (1 up), or 0 when the name is absent.

   function Field (Row : Field_Vectors.Vector; Index : Positive) return String;

   function Parse (Text : String; Present : out Boolean) return Long_Float;
   --  A dash gives Present = False. A bad number raises Constraint_Error.

end Fixture_Reader;
