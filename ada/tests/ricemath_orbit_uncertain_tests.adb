with Ada.Directories;
with Ada.Strings.Fixed;
with Ada.Text_IO;
with AUnit.Assertions; use AUnit.Assertions;
with Ricemath_Orbit.Anomaly;
with Ricemath_Orbit.Float_Ops;
with Ricemath_Orbit.Measured_Anomaly;
with Ricemath_Orbit.Uncertain;

package body Ricemath_Orbit_Uncertain_Tests is

   use Ricemath_Orbit;

   package A64 is new Ricemath_Orbit.Anomaly (Long_Float);
   package A32 is new Ricemath_Orbit.Anomaly (Float);
   package U64 is new Ricemath_Orbit.Uncertain (Long_Float);
   package M64 is new Ricemath_Orbit.Measured_Anomaly (Long_Float, A64, U64);
   subtype Measured is U64.Measured;
   package Ops is new Ricemath_Orbit.Float_Ops (Long_Float);
   use type U64.Note_Kind;

   function Ref_Path return String is
     (if Ada.Directories.Exists ("tests/data/uncertain_reference.tsv")
      then "tests/data/uncertain_reference.tsv"
      else "../tests/data/uncertain_reference.tsv");

   function Close (A, B : Long_Float) return Boolean is
     (abs (A - B) <= 1.0e-12 * Long_Float'Max (abs B, 1.0));

   function Field (Line : String; N : Positive) return String is
      First : Positive := Line'First;
      Count : Positive := 1;
   begin
      for I in Line'Range loop
         if Line (I) = ASCII.HT then
            if Count = N then
               return Line (First .. I - 1);
            end if;
            Count := Count + 1;
            First := I + 1;
         end if;
      end loop;
      return Line (First .. Line'Last);
   end Field;

   function Call
     (Name : String; A, E : Long_Float; Std_A, Std_E : Long_Float)
      return U64.Propagated
   is
      X  : constant Measured := (A, Std_A);
      Ec : constant Measured := (E, Std_E);
   begin
      if Name = "true_from_eccentric" then
         return M64.True_From_Eccentric (X, Ec);
      elsif Name = "eccentric_from_true" then
         return M64.Eccentric_From_True (X, Ec);
      elsif Name = "mean_from_eccentric" then
         return M64.Mean_From_Eccentric (X, Ec);
      elsif Name = "true_from_hyperbolic" then
         return M64.True_From_Hyperbolic (X, Ec);
      elsif Name = "hyperbolic_from_true" then
         return M64.Hyperbolic_From_True (X, Ec);
      end if;
      return M64.Mean_From_Hyperbolic (X, Ec);
   end Call;

   function Is_Anomaly (Name : String) return Boolean is
     (Name in "true_from_eccentric" | "eccentric_from_true"
        | "mean_from_eccentric" | "true_from_hyperbolic"
        | "hyperbolic_from_true" | "mean_from_hyperbolic");

   procedure Test_Reference
     (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
      F    : Ada.Text_IO.File_Type;
      Rows : Natural := 0;
   begin
      Ada.Text_IO.Open (F, Ada.Text_IO.In_File, Ref_Path);
      while not Ada.Text_IO.End_Of_File (F) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (F);
         begin
            if Line'Length > 0 and then Line (Line'First) /= '#'
              and then Is_Anomaly (Field (Line, 1))
            then
               declare
                  Ins   : constant String := Field (Line, 3);
                  Comma : constant Natural :=
                    Ada.Strings.Fixed.Index (Ins, ",");
                  A     : constant Long_Float :=
                    Long_Float'Value (Ins (Ins'First .. Comma - 1));
                  E     : constant Long_Float :=
                    Long_Float'Value (Ins (Comma + 1 .. Ins'Last));
                  Slot  : constant Natural := Natural'Value (Field (Line, 2));
                  --  A unit deviation on one input, the other exact: the
                  --  standard deviation is the absolute derivative.
                  R     : constant U64.Propagated :=
                    Call (Field (Line, 1), A, E,
                          (if Slot = 0 then 1.0 else 0.0),
                          (if Slot = 1 then 1.0 else 0.0));
                  Plain : constant Long_Float :=
                    Long_Float'Value (Field (Line, 4));
                  D     : constant Long_Float :=
                    Long_Float'Value (Field (Line, 5));
               begin
                  Assert (R.Ok, "ok " & Field (Line, 1));
                  Assert (Close (U64.Value (R.Item), Plain), "value");
                  Assert (Close (R.Grad (Slot + 1), D), "gradient");
                  Assert (Close (U64.Std_Dev (R.Item), abs D), "std_dev");
                  Rows := Rows + 1;
               end;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (F);
      Assert (Rows >= 12, "anomaly rows were checked");
   end Test_Reference;

   procedure Test_Plain_Compatible
     (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
      P   : constant A64.Result := A64.True_From_Eccentric (0.5, 0.3);
      M   : constant U64.Propagated :=
        M64.True_From_Eccentric ((0.5, 0.01), (0.3, 0.0));
      P32 : constant A32.Result := A32.Mean_From_Eccentric (0.5, 0.3);
   begin
      Assert (P.Ok and then P32.Ok and then M.Ok, "ok");
      Assert (U64.Value (M.Item) = P.Value, "nominal bits");
      Assert (A64.True_From_Eccentric (1.0, 1.0).Err.Kind = Invalid_Input,
              "plain error unchanged");
   end Test_Plain_Compatible;

   procedure Test_Covariance (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Corr : U64.Correlation := U64.Identity;
      Ind, Cor, Half, Exact : U64.Propagated;
      X  : constant Measured := (0.5, 0.01);
      E  : constant Measured := (0.3, 0.02);
      Gx, Ge : Long_Float;
   begin
      Ind := M64.Mean_From_Eccentric (X, E);
      Gx := Ind.Grad (1);
      Ge := Ind.Grad (2);
      Assert (Close (U64.Std_Dev (Ind.Item),
                     Ops.Sqrt ((Gx * 0.01) ** 2 + (Ge * 0.02) ** 2)),
              "independent");
      Corr (1, 2) := 0.6;
      Corr (2, 1) := 0.6;
      Cor := M64.Mean_From_Eccentric (X, E, Corr);
      Assert (Close (U64.Std_Dev (Cor.Item),
                     Ops.Sqrt ((Gx * 0.01) ** 2 + (Ge * 0.02) ** 2
                               + 2.0 * 0.6 * Gx * 0.01 * Ge * 0.02)),
              "correlated");
      Half := M64.Mean_From_Eccentric (X, (0.3, 0.0));
      Assert (Close (U64.Std_Dev (Half.Item), abs (Gx * 0.01)),
              "partly exact");
      Exact := M64.Mean_From_Eccentric ((0.5, 0.0), (0.3, 0.0));
      Assert (U64.Std_Dev (Exact.Item) = 0.0, "all exact");
      Corr (2, 1) := 0.5;
      Assert (not M64.Mean_From_Eccentric (X, E, Corr).Ok, "asymmetric");
   end Test_Covariance;

   procedure Test_Errors (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Inf : constant Long_Float := Ops.Infinity;
      R   : U64.Propagated;
      W   : U64.Propagated;
      Bads : constant array (1 .. 3) of Long_Float :=
        [-1.0, Inf, Ops.NaN];
   begin
      for Bad of Bads loop
         R := M64.True_From_Eccentric ((0.5, Bad), (0.3, 0.0));
         Assert (not R.Ok and then R.Err.Kind = Invalid_Input
                 and then Image (R.Err.Name) = "std_dev", "std_dev named");
      end loop;
      R := M64.True_From_Eccentric ((0.5, 0.0), (1.5, 0.0));
      Assert (not R.Ok and then Image (R.Err.Name) = "e", "nominal reason");
      W := M64.True_From_Eccentric ((0.5, 0.0), (0.99, 0.01));
      Assert (W.Ok, "range warning is no error");
      Assert (U64.Image (U64.Note_Of (W.Item)) = "near_limit: e",
              "note image");
      W := M64.Mean_From_Hyperbolic ((1.0, 0.0), (1.01, 0.01));
      Assert (U64.Image (U64.Note_Of (W.Item)) = "near_limit: e",
              "hyperbola");
   end Test_Errors;

   Slope_Step : constant Long_Float := 1.0e-4;

   function Two_Sided (Sides : U64.Side_Array) return U64.Gradient is
     ([1 => (if Sides (1) < 0 then 1.0 else 2.0), others => 0.0]);

   procedure Test_Seams (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      S    : U64.Input_Set;
      Seam : U64.Seam_Array (1 .. 1);
      R    : U64.Propagated;
   begin
      S.Count := 1;
      S.Names (1) := To_Text ("x");
      S.Std_Dev (1) := 0.1;
      Seam (1) := (Name => To_Text ("x"), Distance => 0.05, Std_Dev => 0.1,
                   Step => Slope_Step, Side => -1);
      R := U64.Make_With_Seams
        (0.0, Seam, Two_Sided'Access, S, (others => <>));
      Assert (R.Ok and then U64.Is_Available (R.Item), "corner available");
      Assert (U64.Note_Of (R.Item).Kind = U64.Near_Limit, "corner note");
      Assert (Close (R.Grad (1), 2.0 * (0.2 + Slope_Step) / 0.2), "scaled");
      Assert (Close (U64.Std_Dev (R.Item), 0.2 + Slope_Step), "u + s");
      Seam (1).Step := 0.5;
      R := U64.Make_With_Seams
        (0.0, Seam, Two_Sided'Access, S, (others => <>));
      Assert (not U64.Is_Available (R.Item), "jump is unavailable");
      Assert (U64.Image (U64.Note_Of (R.Item))'Length > 12, "reason shown");
      begin
         declare
            V : constant Long_Float := U64.Value (R.Item);
         begin
            Assert (False, "read must raise" & Long_Float'Image (V));
         end;
      exception
         when U64.Unavailable_Error => null;
      end;
      S.Std_Dev (1) := 0.0;
      Seam (1).Std_Dev := 0.0;
      Seam (1).Distance := 0.0;
      Seam (1).Step := 0.0;
      R := U64.Make_With_Seams
        (0.0, Seam, Two_Sided'Access, S, (others => <>));
      Assert (R.Ok and then U64.Std_Dev (R.Item) = 0.0, "zero uncertainty");
   end Test_Seams;

   overriding procedure Register_Tests (T : in out Test_Case) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine
        (T, Test_Reference'Access, "Measured calls match the reference");
      Register_Routine
        (T, Test_Plain_Compatible'Access, "Plain calls are unchanged");
      Register_Routine
        (T, Test_Covariance'Access, "Covariance and exact inputs");
      Register_Routine
        (T, Test_Errors'Access, "Errors and range warnings");
      Register_Routine (T, Test_Seams'Access, "Corners and jumps");
   end Register_Tests;

   overriding function Name (T : Test_Case) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Ricemath_Orbit.Uncertain");
   end Name;

end Ricemath_Orbit_Uncertain_Tests;
