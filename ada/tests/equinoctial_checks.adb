with Ada.Numerics, Fixture_Reader, AUnit.Assertions, Replay; use Fixture_Reader; use AUnit.Assertions;
with Ricemath_Orbit.Float_Ops, Ricemath_Orbit.Kepler;
package body Equinoctial_Checks is
   package O is new Ricemath_Orbit.Float_Ops (Real);
   package K is new Ricemath_Orbit.Kepler (Real);
   package R is new Replay (Real); Which : Positive := 1; Tau : constant Real := Real (Long_Float'(2.0 * Ada.Numerics.Pi));
   function Values (E : Ty.Equinoctial) return Reals is ([E.P, E.F, E.G, E.H, E.K, E.L]);
   function Values (E : Ty.Classical) return Reals is ([E.P, E.E, E.I, E.Raan, E.Argp, E.Nu]);
   function Values (S : Ty.State) return Reals is ([S.R (1), S.R (2), S.R (3), S.V (1), S.V (2), S.V (3)]);
   function Wrap (X : Real) return Real is (O.Atan2 (O.Sin (X), O.Cos (X)));
   function Scalar (N : Positive; F, G, X : Real) return Q.Result is (if N = 5 then Q.Mean_Longitude_From_True (F, G, X)
      elsif N = 6 then Q.Eccentric_Longitude_From_Mean (F, G, X) else Q.True_Longitude_From_Mean (F, G, X));
   function Call (Opt, Field : String; Args : R.Real_Vectors.Vector) return R.Outcome is pragma Unreferenced (Opt);
      function P (I : Positive) return Real is (Args.Element (I)); E : Ty.Equinoctial; Vals : Reals (1 .. 6);
      Names : constant array (1 .. 3, 1 .. 6) of String (1 .. 4) := [["r_x ", "r_y ", "r_z ", "v_x ", "v_y ", "v_z "],
         ["p   ", "f   ", "g   ", "h   ", "k   ", "l   "], ["p   ", "e   ", "i   ", "raan", "argp", "nu  "]]; Row : Positive := 2; begin if Which = 1 or else Which = 4 then E := (P (1), P (2), P (3), P (4), P (5), P (6)); end if; case Which is
         when 1 => declare Z : constant Q.State_Result := Q.Equinoctial_To_State (E, P (7)); begin if not Z.Ok then return (Ok => False, Err => Z.Err); end if;
               Vals := Values (Z.Value); Row := 1; end; when 2 | 3 => declare Z : constant Q.Equinoctial_Result := (if Which = 2 then Q.State_To_Equinoctial
                    (([P (1), P (2), P (3)], [P (4), P (5), P (6)]), P (7)) else Q.Classical_To_Equinoctial ((P (1), P (2), P (3), P (4), P (5), P (6)))); begin
               if not Z.Ok then return (Ok => False, Err => Z.Err); end if; Vals := Values (Z.Value); end; when others => declare
               Z : constant Q.Classical_Result := Q.Equinoctial_To_Classical (E); begin if not Z.Ok then return (Ok => False, Err => Z.Err); end if;
               Vals := Values (Z.Value); Row := 3; end; end case; for I in 1 .. 6 loop if Field & [1 .. 4 - Field'Length => ' '] = Names (Row, I) then
            return (Ok => True, Value => Vals (I)); end if; end loop; raise Program_Error with "unknown field"; end Call;
   procedure Fixtures (Root : String) is
      procedure Go (N : Positive; Name, File : String; Rows, Errors : Natural) is Z : R.Report; begin Which := N; Z := R.Run (Root & File, Name, Call'Access);
         Assert (Z.Failures = 0, Name & Z.First_Failure); Assert (Z.Rows = Rows and Z.Error_Rows = Errors, Name & " counts"); end Go;
      F : constant String := (if Real'Digits <= 6 then "_f32" else ""); begin Go (1, "equinoctial_to_state", "fixtures/values" & F & ".tsv", 96, 24);
      Go (2, "state_to_equinoctial", "fixtures/values" & F & ".tsv", 138, 24); Go (3, "classical_to_equinoctial", "fixtures/values" & F & ".tsv",
          (if Real'Digits <= 6 then 98 else 103), (if Real'Digits <= 6 then 20 else 19));
      Go (4, "equinoctial_to_classical", "fixtures/values" & F & ".tsv", 97, 19); end Fixtures;
   procedure Longitudes (Root : String) is F : constant String := (if Real'Digits <= 6 then "_f32" else "");
      Tab : constant Table := Read (Root & "data/equinoctial_longitude" & F & ".tsv"); Counts, Errors : array (5 .. 7) of Natural := [others => 0];
      function Num (Row : Field_Vectors.Vector; I : Positive) return Long_Float is Present : Boolean; begin return Parse (Field (Row, I), Present); end Num;
      use type Ricemath_Orbit.Error_Kind; begin for Row of Tab.Rows loop declare Name : constant String := Field (Row, 1); N : constant Positive :=
              (if Name = "mean_longitude_from_true" then 5 elsif Name = "eccentric_longitude_from_mean" then 6 else 7); Z : constant Q.Result := Scalar
              (N, Real (Num (Row, 2)), Real (Num (Row, 3)), Real (Num (Row, 4))); Want : constant String := Field (Row, 5); begin if Want /= "-" then
               Errors (N) := Errors (N) + 1; Assert (not Z.Ok and then Z.Err.Kind = Ricemath_Orbit.Invalid_Input
                       and then Ricemath_Orbit.Image (Z.Err.Name) = Want, Name & " error"); else Counts (N) := Counts (N) + 1; declare
                  Oracle : constant Long_Float := Num (Row, 6); Bound : constant Long_Float := Num (Row, 8) * Long_Float (O.Epsilon) * Num (Row, 7);
                  package LO is new Ricemath_Orbit.Float_Ops (Long_Float);
                  function W (X : Long_Float) return Long_Float is (LO.Atan2 (LO.Sin (X), LO.Cos (X))); begin
                  Assert (Z.Ok and then Z.Value >= 0.0 and then Z.Value < Tau, Name & " range");
                  Assert (abs W (Long_Float (Z.Value) - Oracle) <= Bound, Name & " oracle"); Assert (abs W (Num (Row, 9) - Oracle) <= Bound, Name & " cross");
               end; end if; end; end loop; for N in 5 .. 7 loop Assert (Counts (N) = 32 and Errors (N) = 13, "longitude counts"); end loop; end Longitudes;
   procedure Longitude_Properties is Tol : constant Real := 4096.0 * O.Epsilon; Mean, Back, Ecc, E, F, G, Residual : Real; begin
      for Numerator of Reals'[0.0, 1.0, 5000.0, 9500.0] loop E := Numerator / 10000.0; for Lp of Reals'[0.0, 1.0, 3.0, -2.0] loop
            F := E * O.Cos (Lp); G := E * O.Sin (Lp); for Angle of Reals'[0.0, 1.0, -2.0, 3.0, 15.0] loop
               Mean := Q.Mean_Longitude_From_True (F, G, Angle).Value; Back := Q.True_Longitude_From_Mean (F, G, Mean).Value;
               Ecc := Q.Eccentric_Longitude_From_Mean (F, G, Mean).Value; Residual := Ecc - F * O.Sin (Ecc) + G * O.Cos (Ecc) - Mean;
               Assert (abs Wrap (Back - Angle) <= Tol, "longitude inverse"); Assert (abs Wrap (Residual) <= Tol, "longitude equation"); if Lp = 0.0 then
                  Assert (abs Wrap (Back - K.True_From_Mean (Mean, E).Value) <= Tol, "classical longitude agreement"); end if; end loop; end loop; end loop;
   end Longitude_Properties;
   procedure Boundaries is Tol : constant Real := 512.0 * O.Epsilon; E : constant Real := 1.0 - O.Epsilon; Z : Q.Result; use type Ricemath_Orbit.Error_Kind;
      Expected : constant array (1 .. 3) of Character := ['f', 'g', 'e']; begin for N in 5 .. 7 loop
         for Angle of Reals'[-0.0, Tau, -Tau, Real'Last, -Real'Last] loop Z := Scalar (N, 0.0, -0.0, Angle);
            Assert (Z.Ok and then Z.Value >= 0.0 and then Z.Value < Tau, "circular range"); Assert (abs Wrap (O.Sin (Z.Value) - O.Sin (Angle)) <= Tol
                    and abs (O.Cos (Z.Value) - O.Cos (Angle)) <= Tol, "extreme turns"); end loop; for J in 1 .. 3 loop
            Z := Scalar (N, (if J = 1 then O.NaN else 1.0), (if J <= 2 then O.NaN else 0.0), O.NaN);
            Assert (not Z.Ok and then Z.Err.Kind = Ricemath_Orbit.Invalid_Input and then Ricemath_Orbit.Image (Z.Err.Name) = "" & Expected (J), "input order");
         end loop; end loop; for Mean of Reals'[0.0, O.Epsilon, 1.0 / 100.0, Real (Ada.Numerics.Pi), -1.0] loop
         Z := Q.Eccentric_Longitude_From_Mean (E, 0.0, Mean); Assert (Z.Ok and then abs Wrap (Z.Value - E * O.Sin (Z.Value) - Mean) <= Tol,
                 "near parabolic equation"); Z := Q.True_Longitude_From_Mean (E, 0.0, Mean);
         Assert (Z.Ok and then Z.Value >= 0.0 and then Z.Value < Tau, "near parabolic range"); end loop; end Boundaries;
   function Sample (N : Real) return Ty.State is I : constant Real := N * 6.0 / 10.0; E : constant Real := N * 18.0 / 100.0; Co : constant Real := O.Cos (0.7);
      So : constant Real := O.Sin (0.7); Ci : constant Real := O.Cos (I); Si : constant Real := O.Sin (I); Cu : constant Real := O.Cos (1.1);
      Su : constant Real := O.Sin (1.1); Rad : constant Ty.Vector := [Co * Cu - So * Su * Ci, So * Cu + Co * Su * Ci, Su * Si];
      Trans : constant Ty.Vector := [-Co * Su - So * Cu * Ci, -So * Su + Co * Cu * Ci, Cu * Si]; W : constant Real := 1.0 + E * O.Cos (0.3); S : Ty.State; begin
      for J in 1 .. 3 loop S.R (J) := 2.0 / W * Rad (J); S.V (J) := (E * O.Sin (0.3) * Rad (J) + W * Trans (J)) / O.Sqrt (2.0); end loop; return S; end Sample;
   procedure Elements is Tol : constant Real := (if Real'Digits <= 6 then 1.0E-4 else 1.0E-12); type Classics is array (Positive range <>) of Ty.Classical;
      Cases : constant Classics := [(2.0, 0.02, 0.02, 0.3, 0.8, -2.0), (2.0, 0.2, 0.7, 5.9, 5.8, 2.5),
         (2.0, 0.5, 1.5, 2.0, 3.0, -0.1), (2.0, 0.9, 2.9, 4.0, 0.1, 0.7), (2.0, 1.2, 2.0, 0.1, 6.0, 0.5)]; Z : Q.Equinoctial_Result;
      use type Ricemath_Orbit.Error_Kind; begin for N in 0 .. 5 loop declare S : constant Ty.State := Sample (Real (N));
            Eq : constant Q.Equinoctial_Result := Q.State_To_Equinoctial (S, 1.0); Back : constant Q.State_Result := Q.Equinoctial_To_State (Eq.Value, 1.0);
            X : constant Reals := Values (S); Y : constant Reals := Values (Back.Value); begin for J in X'Range loop
               Assert (abs (X (J) - Y (J)) <= Tol * O.F_Max (1.0E-15, O.F_Max (abs X (J), abs Y (J))), "state round trip"); end loop; end; end loop;
      for C of Cases loop declare Back : constant Ty.Classical := Q.Equinoctial_To_Classical (Q.Classical_To_Equinoctial (C).Value).Value;
            X : constant Reals := Values (C); Y : constant Reals := Values (Back); begin for J in 1 .. 3 loop
               Assert (abs (X (J) - Y (J)) <= Tol * abs X (J), "element round trip"); end loop; for J in 4 .. 6 loop
               Assert (abs Wrap (X (J) - Y (J)) <= Tol, "angle round trip"); end loop; end; end loop;
      Z := Q.State_To_Equinoctial (([1.0, 0.0, 0.0], [0.0, 1.0, 0.0]), 1.0); for J in 2 .. 6 loop
         Assert (abs Values (Z.Value) (J) <= 1.0E-15, "circular equatorial"); end loop; Z := Q.State_To_Equinoctial (([1.0, 0.0, 0.0], [0.0, -1.0, 0.0]), 1.0);
      Assert (not Z.Ok and then Z.Err.Kind = Ricemath_Orbit.No_Value, "retrograde"); Assert (Ricemath_Orbit.Image (Q.Equinoctial_To_State
        ((P => -1.0, others => 0.0), 1.0).Err.Name) = "p", "negative p"); Z := Q.Classical_To_Equinoctial ((1.0, 0.5, Real (Ada.Numerics.Pi), 1.0, 2.0, 0.5));
      if Real'Digits <= 6 then Assert (not Z.Ok and then Ricemath_Orbit.Image (Z.Err.Name) = "i", "f32 pi"); else
         Assert (Z.Ok and then abs Z.Value.H > 1.0E15 and then abs Z.Value.K > 1.0E15, "f64 pi"); end if; end Elements;
   --  Multiple invalid fields must return the first error, with Rust text.
   procedure Error_Order is
      use type Ricemath_Orbit.Error_Kind;
      E : Ty.Equinoctial := (P => 0.0, others => O.NaN);
      S : Ty.State := ([0.0, 0.0, 0.0], [others => O.NaN]);
      Z : Q.Equinoctial_Result;
      C : Ty.Classical := (P => 1.0, E => -1.0, others => O.NaN);
      Names : constant array (1 .. 6) of Character := ['p', 'f', 'g', 'h', 'k', 'l'];
      procedure Check (Err : Ricemath_Orbit.Error; Name, Reason : String) is
      begin
         Assert (Err.Kind = Ricemath_Orbit.Invalid_Input
                 and then Ricemath_Orbit.Image (Err.Name) = Name
                 and then Ricemath_Orbit.Image (Err.Reason) = Reason,
                 "ordered error: " & Name);
      end Check;
   begin
      for J in Names'Range loop
         Check (Q.Equinoctial_To_State (E, O.NaN).Err, "" & Names (J),
                (if J = 1 then "must be finite and greater than 0"
                 else "must be finite"));
         Check (Q.Equinoctial_To_Classical (E).Err, "" & Names (J),
                (if J = 1 then "must be finite and greater than 0"
                 else "must be finite"));
         case J is
            when 1 => E.P := 1.0;
            when 2 => E.F := 0.0;
            when 3 => E.G := 0.0;
            when 4 => E.H := 0.0;
            when 5 => E.K := 0.0;
            when others => E.L := 0.0;
         end case;
      end loop;
      Check (Q.Equinoctial_To_State (E, O.NaN).Err, "mu",
             "must be finite and greater than 0");
      Check (Q.State_To_Equinoctial (S, O.NaN).Err, "r", "must be nonzero");
      S.R (1) := O.NaN;
      Check (Q.State_To_Equinoctial (S, O.NaN).Err, "r", "must be finite");
      S.R := [1.0, 0.0, 0.0];
      Check (Q.State_To_Equinoctial (S, O.NaN).Err, "v", "must be finite");
      S.V := [0.0, 0.0, 0.0];
      Check (Q.State_To_Equinoctial (S, O.NaN).Err, "mu",
             "must be finite and greater than 0");
      Z := Q.State_To_Equinoctial (S, 1.0);
      Assert (not Z.Ok and then Z.Err.Kind = Ricemath_Orbit.No_Value
              and then Ricemath_Orbit.Image (Z.Err.Reason) =
                "radial motion has no orbital frame", "radial reason");
      Check (Q.Classical_To_Equinoctial (C).Err, "e",
             "must be finite and at least 0");
      C.E := 0.0;
      Check (Q.Classical_To_Equinoctial (C).Err, "i",
             "must be finite and in [0, pi]");
      C.I := 0.0;
      Check (Q.Classical_To_Equinoctial (C).Err, "raan", "must be finite");
      C.Raan := 0.0;
      Check (Q.Classical_To_Equinoctial (C).Err, "argp", "must be finite");
      C.Argp := 0.0;
      Check (Q.Classical_To_Equinoctial (C).Err, "nu", "must be finite");
   end Error_Order;
   procedure Run (Root : String) is begin Fixtures (Root); Longitudes (Root); Error_Order; Elements; Longitude_Properties; Boundaries; end Run;
end Equinoctial_Checks;
