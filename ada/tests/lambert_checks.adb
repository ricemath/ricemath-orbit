with Ada.Strings.Fixed;
with AUnit.Assertions; use AUnit.Assertions;
with Fixture_Reader; use Fixture_Reader;
with Replay;
with Ricemath_Orbit.Float_Ops;
with Ricemath_Orbit.Vector;
package body Lambert_Checks is
   use Ricemath_Orbit;
   package O is new Ricemath_Orbit.Float_Ops (Real);
   package V is new Ricemath_Orbit.Vector (Real, Ty);
   package R is new Replay (Real);
   use type Ty.Direction;
   function Pick (Z : Ty.Lambert; F : String) return Real is
     (if F = "v1_x" then Z.V1 (1) elsif F = "v1_y" then Z.V1 (2)
      elsif F = "v1_z" then Z.V1 (3) elsif F = "v2_x" then Z.V2 (1)
      elsif F = "v2_y" then Z.V2 (2) else Z.V2 (3));
   function Call (Opt, Field : String; Args : R.Real_Vectors.Vector) return R.Outcome is
      function P (I : Positive) return Real is (Args.Element (I));
      Z : constant L.Lambert_Result := L.Lambert
        ([P (1), P (2), P (3)], [P (4), P (5), P (6)], P (7), P (8),
         (if Opt = "prograde" then Ty.Prograde else Ty.Retrograde));
   begin
      return (if Z.Ok then (Ok => True, Value => Pick (Z.Value, Field))
              else (Ok => False, Err => Z.Err));
   end Call;
   function Number (S : String) return Long_Float is
      Present : Boolean;
   begin
      return Parse (S, Present);
   end Number;
   function Vec (S : String) return Ty.Vector is
      A : Ty.Vector; Start : Positive := S'First; J : Positive := 1;
   begin
      for I in S'Range loop
         if S (I) = ',' then
            A (J) := Real (Number (S (Start .. I - 1))); J := J + 1; Start := I + 1;
         end if;
      end loop;
      A (J) := Real (Number (S (Start .. S'Last))); return A;
   end Vec;
   --  Given all generated rows, when either precision runs, then O/X bounds
   --  and error kinds and names agree. Counts ensure no row is skipped.
   procedure Fixtures (Root : String) is
      Suffix : constant String := (if Real'Digits <= 6 then "_f32" else "");
      Z : constant R.Report := R.Run
        (Root & "fixtures/values" & Suffix & ".tsv", "lambert", Call'Access);
      procedure Extra (Name : String; Count, Errors : Natural) is
         Tab : constant Table := Read (Root & "data/" & Name & Suffix & ".tsv");
         N, E : Natural := 0;
      begin
         for Row of Tab.Rows loop
            declare
               F : constant String := Field (Row, 1); Variant : constant String := Field (Row, 2);
               A : constant Ty.Vector := Vec (Field (Row, 3)); B : constant Ty.Vector := Vec (Field (Row, 4));
               Mu : constant Real := Real (Number (Field (Row, 6)));
               D : constant Ty.Direction := (if Field (Row, 7) = "prograde" then Ty.Prograde else Ty.Retrograde);
               Want : constant String := Field (Row, 10);
               Y : Real := 0.0; Good : Boolean; Err : Ricemath_Orbit.Error;
            begin
               if F = "lambert_multi" then
                  declare
                     X : constant L.Lambert_Result := L.Lambert_Multi (A, B, Real (Number (Field (Row, 5))), Mu, D,
                       L.Revolution_Count'Value (Field (Row, 8)), Field (Row, 9) = "1");
                     Slash : constant Natural := Ada.Strings.Fixed.Index (Variant, "/");
                  begin
                     Good := X.Ok; if Good then Y := Pick (X.Value, Variant (Slash + 1 .. Variant'Last)); else Err := X.Err; end if;
                  end;
               elsif F = "lambert_min_energy" then
                  declare X : constant L.Minimum_Result := L.Lambert_Min_Energy (A, B, Mu, D); begin
                     Good := X.Ok; if Good then Y := (if Variant = "a_m" then X.Axis else X.Time); else Err := X.Err; end if;
                  end;
               else
                  declare X : constant L.Result := L.Lambert_Parabolic_Time (A, B, Mu, D); begin
                     Good := X.Ok; if Good then Y := X.Value; else Err := X.Err; end if;
                  end;
               end if;
               N := N + 1;
               if Want /= "-" then
                  E := E + 1;
                  Assert (not Good and then (if Want = "NoValue" then Err.Kind = No_Value
                    else Err.Kind = Invalid_Input and then Image (Err.Name) = Want), F & " error " & Want);
               else
                  declare
                     Oracle : constant Long_Float := Number (Field (Row, 11));
                     Scale : constant Long_Float := Number (Field (Row, 12));
                     Bound : constant Long_Float := Number (Field (Row, 13)) * Long_Float (O.Epsilon) * Scale;
                  begin
                     Assert (Good, F & " unexpected error");
                     Assert (abs (Long_Float (Y) - Oracle) <= Bound, F & " O row" & Natural'Image (N));
                     Assert (abs (Long_Float (Y) - Number (Field (Row, 14))) <= Bound + abs (Number (Field (Row, 14)) - Oracle), F & " X");
                  end;
               end if;
            end;
         end loop;
         Assert (N = Count and E = Errors, Name & " counts");
      end Extra;
   begin
      Assert (Z.Failures = 0, Z.First_Failure);
      Assert (Z.Rows = 164 and Z.Error_Rows = 32, "lambert counts");
      Extra ("lambert_multi", 1224, 72); Extra ("lambert_bounds", 174, 30);
   end Fixtures;
   procedure Run (Root : String) is
   begin
      Fixtures (Root);
   end Run;
end Lambert_Checks;
