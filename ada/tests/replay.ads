--  The replay helper (test code), ported from tests/common/mod.rs.
--  Column error: "NoValue" needs a No_Value error; "InvalidInput:<name>" needs an
--  Invalid_Input error with that name.
--  Other rows: |y - o| <= k * eps * scale (a row with scale 0 must give exactly o).
--  Route X: |y - x| <= k * eps * scale + |x - o| where the row has an x.
--  The function under test gets the option and the field of the column
--  "variant" (<option>/<field> or <field>) and the arguments a1 .. a8 that are
--  not "-".
with Ada.Containers.Vectors;
with Ricemath_Orbit;
with Fixture_Reader;
with Fixture_Reader;

generic
   type Real is digits <>;
package Replay is

   package Real_Vectors is new Ada.Containers.Vectors (Positive, Real);

   type Outcome (Ok : Boolean := True) is record
      case Ok is
         when True  => Value : Real := 0.0;
         when False => Err   : Ricemath_Orbit.Error;
      end case;
   end record;

   type Call_Function is access function
     (Option, Field : String; Args : Real_Vectors.Vector) return Outcome;

   type Report is record
      Rows, Error_Rows, X_Rows : Natural := 0;
      Failures                 : Natural := 0;
      First_Failure            : String (1 .. 160) := [others => ' '];
   end record;

   procedure Check_Row
     (R : in out Report; Row : Fixture_Reader.Field_Vectors.Vector;
      T : Fixture_Reader.Table; Got : Outcome);
   --  Check one row from either fixture schema with the same O/X bounds.
   function Check_Error (Want : String; Got : Outcome) return Boolean;
   procedure Check_Value (R : in out Report; Row : Fixture_Reader.Field_Vectors.Vector; T : Fixture_Reader.Table; Got : Real);
   --  Reuse the same O/X bounds and error checks for other fixture schemas.
   function Run (File, Name : String; F : Call_Function) return Report;
   --  Runs every row of the function Name in the fixture file File.
   --  Raises Fixture_Reader.Fixture_Error for a fixture problem.

end Replay;
