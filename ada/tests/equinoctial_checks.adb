with Ada.Numerics;
with AUnit.Assertions; use AUnit.Assertions;
with Replay;
with Ricemath_Orbit.Float_Ops;
with Ricemath_Orbit.Kepler;
package body Equinoctial_Checks is
   package O is new Ricemath_Orbit.Float_Ops (Real);
   package K is new Ricemath_Orbit.Kepler (Real);
   package R is new Replay (Real);
   type Reals is array (Positive range <>) of Real;
   Which : Positive := 1;
   Tau : constant Real := Real (Long_Float'(2.0 * Ada.Numerics.Pi));
   function Values (E : Ty.Equinoctial) return Reals is
     ([E.P, E.F, E.G, E.H, E.K, E.L]);
   function Values (E : Ty.Classical) return Reals is
     ([E.P, E.E, E.I, E.Raan, E.Argp, E.Nu]);
   function Values (S : Ty.State) return Reals is
     ([S.R (1), S.R (2), S.R (3), S.V (1), S.V (2), S.V (3)]);
   function Wrap (X : Real) return Real is (O.Atan2 (O.Sin (X), O.Cos (X)));
   function Scalar (N : Positive; F, G, X : Real) return Q.Result is
     (if N = 5 then Q.Mean_Longitude_From_True (F, G, X)
      elsif N = 6 then Q.Eccentric_Longitude_From_Mean (F, G, X)
      else Q.True_Longitude_From_Mean (F, G, X));
   function Call (Opt, Field : String; Args : R.Real_Vectors.Vector)
      return R.Outcome
   is
      pragma Unreferenced (Opt);
      function P (I : Positive) return Real is (Args.Element (I));
      E : Ty.Equinoctial;
      Vals : Reals (1 .. 6);
      Names : constant array (1 .. 3, 1 .. 6) of String (1 .. 4) :=
        [["r_x ", "r_y ", "r_z ", "v_x ", "v_y ", "v_z "],
         ["p   ", "f   ", "g   ", "h   ", "k   ", "l   "],
         ["p   ", "e   ", "i   ", "raan", "argp", "nu  "]];
      Row : Positive := 2;
   begin
      if Which >= 5 then
         declare
            Z : constant Q.Result := Scalar (Which, P (1), P (2), P (3));
         begin
            return (if Z.Ok then (Ok => True, Value => Z.Value)
                    else (Ok => False, Err => Z.Err));
         end;
      end if;
      if Which /= 2 then
         E := (P (1), P (2), P (3), P (4), P (5), P (6));
      end if;
      case Which is
         when 1 =>
            declare
               Z : constant Q.State_Result := Q.Equinoctial_To_State (E, P (7));
            begin
               if not Z.Ok then return (Ok => False, Err => Z.Err); end if;
               Vals := Values (Z.Value); Row := 1;
            end;
         when 2 | 3 =>
            declare
               Z : constant Q.Equinoctial_Result :=
                 (if Which = 2 then Q.State_To_Equinoctial
                    (([P (1), P (2), P (3)], [P (4), P (5), P (6)]), P (7))
                  else Q.Classical_To_Equinoctial
                    ((P (1), P (2), P (3), P (4), P (5), P (6))));
            begin
               if not Z.Ok then return (Ok => False, Err => Z.Err); end if;
               Vals := Values (Z.Value);
            end;
         when others =>
            declare
               Z : constant Q.Classical_Result := Q.Equinoctial_To_Classical (E);
            begin
               if not Z.Ok then return (Ok => False, Err => Z.Err); end if;
               Vals := Values (Z.Value); Row := 3;
            end;
      end case;
      for I in 1 .. 6 loop
         if Field & (1 .. 4 - Field'Length => ' ') = Names (Row, I) then
            return (Ok => True, Value => Vals (I));
         end if;
      end loop;
      raise Program_Error with "unknown field";
   end Call;
   procedure Fixtures (Root : String) is
      procedure Go (N : Positive; Name, File : String; Rows, Errors : Natural) is
         Z : R.Report;
      begin
         Which := N; Z := R.Run (Root & File, Name, Call'Access);
         Assert (Z.Failures = 0, Name & Z.First_Failure);
         Assert (Z.Rows = Rows and Z.Error_Rows = Errors, Name & " counts");
      end Go;
      F : constant String := (if Real'Digits <= 6 then "_f32" else "");
   begin
      Go (1, "equinoctial_to_state", "fixtures/values" & F & ".tsv", 96, 24);
      Go (2, "state_to_equinoctial", "fixtures/values" & F & ".tsv", 138, 24);
      Go (3, "classical_to_equinoctial", "fixtures/values" & F & ".tsv",
          (if Real'Digits <= 6 then 98 else 103),
          (if Real'Digits <= 6 then 20 else 19));
      Go (4, "equinoctial_to_classical", "fixtures/values" & F & ".tsv", 97, 19);
      Go (5, "mean_longitude_from_true", "data/equinoctial_longitude" & F & ".tsv", 45, 13);
      Go (6, "eccentric_longitude_from_mean", "data/equinoctial_longitude" & F & ".tsv", 45, 13);
      Go (7, "true_longitude_from_mean", "data/equinoctial_longitude" & F & ".tsv", 45, 13);
   end Fixtures;
   procedure Run (Root : String) is
   begin
      Fixtures (Root);
   end Run;
end Equinoctial_Checks;
