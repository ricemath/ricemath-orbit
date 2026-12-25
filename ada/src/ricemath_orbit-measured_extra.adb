with Ada.Numerics;
with Ricemath_Orbit.Float_Ops;

package body Ricemath_Orbit.Measured_Extra with SPARK_Mode => Off is

   package Ops is new Ricemath_Orbit.Float_Ops (Real);

   Pi : constant Real := Real (Ada.Numerics.Pi);

   --  Forward-mode dual number: a value and its gradient over the inputs.
   type Dual is record
      V : Real := 0.0;
      G : U.Gradient := [others => 0.0];
   end record;

   function Var (X : Real; N : Positive) return Dual is
     (V => X,
      G => [for I in U.Gradient'Range => (if I = N then 1.0 else 0.0)]);

   function Cst (X : Real) return Dual is (V => X, G => [others => 0.0]);

   function "+" (A, B : Dual) return Dual is
     (V => A.V + B.V,
      G => [for I in U.Gradient'Range => A.G (I) + B.G (I)]);

   function "-" (A, B : Dual) return Dual is
     (V => A.V - B.V,
      G => [for I in U.Gradient'Range => A.G (I) - B.G (I)]);

   function "-" (A : Dual) return Dual is
     (V => -A.V, G => [for I in U.Gradient'Range => -A.G (I)]);

   function "*" (A, B : Dual) return Dual is
     (V => A.V * B.V,
      G => [for I in U.Gradient'Range => A.G (I) * B.V + A.V * B.G (I)]);

   function "/" (A, B : Dual) return Dual is
     (V => A.V / B.V,
      G => [for I in U.Gradient'Range =>
              (A.G (I) * B.V - A.V * B.G (I)) / (B.V * B.V)]);

   function Sqrt (A : Dual) return Dual is
      R : constant Real := Ops.Sqrt (A.V);
   begin
      return (V => R, G => [for I in U.Gradient'Range =>
                              A.G (I) / (2.0 * R)]);
   end Sqrt;

   function Start (Corr : U.Correlation) return U.Input_Set is
     (Count => 0, Names => [others => <>], Values => [others => 0.0],
      Std_Dev => [others => 0.0], Ranges => [others => <>], Corr => Corr);

   procedure Add
     (S : in out U.Input_Set; Name : String; M : Measured;
      Non_Neg : Boolean := False)
   is
      N : constant Positive := S.Count + 1;
   begin
      S.Count := N;
      S.Names (N) := To_Text (Name);
      S.Values (N) := M.Value;
      S.Std_Dev (N) := M.Std_Dev;
      if Non_Neg then
         S.Ranges (N) :=
           (Lo => 0.0, Hi => 0.0, Has_Lo => True, Has_Hi => False);
      end if;
   end Add;

   function Out_Of
     (S : U.Input_Set; Plain : Real; D : Dual) return U.Propagated
   is
      C : constant U.Propagated := U.Check (S);
   begin
      if not C.Ok then
         return C;
      end if;
      return U.Make (Plain, D.G, S, U.Note_Of (C.Item));
   end Out_Of;

   function Bielliptic
     (R1, Rb, R2, Mu : Measured; Corr : U.Correlation := U.Identity)
      return Bielliptic_Propagated
   is
      S : U.Input_Set := Start (Corr);
   begin
      Add (S, "r1", R1, True);
      Add (S, "rb", Rb);
      Add (S, "r2", R2, True);
      Add (S, "mu", Mu, True);
      S.Ranges (2) :=
        (Lo => Ops.F_Max (R1.Value, R2.Value), Hi => 0.0, Has_Lo => True,
         Has_Hi => False);
      declare
         C : constant U.Propagated := U.Check (S);
         P : constant Man.Bi_Elliptic_Result :=
           Man.Bielliptic (R1.Value, Rb.Value, R2.Value, Mu.Value);
      begin
         if not C.Ok then
            return (Ok => False, Err => C.Err);
         end if;
         if not P.Ok then
            return (Ok => False, Err => P.Err);
         end if;
         declare
            A1 : constant Dual := Var (R1.Value, 1);
            B  : constant Dual := Var (Rb.Value, 2);
            A2 : constant Dual := Var (R2.Value, 3);
            M  : constant Dual := Var (Mu.Value, 4);
            One : constant Dual := Cst (1.0);
            Two : constant Dual := Cst (2.0);
            Sm : constant Dual := A1 + B;
            D  : constant Dual := (B - A1) / Sm;
            Q  : constant Dual := Sqrt (Two * B / Sm);
            Dv1 : constant Dual := Sqrt (M / A1) * D / (Q + One);
            X  : constant Dual := A2 / (A2 + B);
            Y  : constant Dual := A1 / (A1 + B);
            Gap : constant Dual := B * (A2 - A1) / ((A2 + B) * (A1 + B));
            Dv2 : constant Dual :=
              Sqrt (Two * M / B) * Gap / (Sqrt (X) + Sqrt (Y));
            Qb : constant Dual := Sqrt (Two * B / (A2 + B));
            Dv3 : constant Dual :=
              -(Sqrt (M / A2) * (B - A2) / (A2 + B) / (One + Qb));
            H1 : constant Dual := (A1 + B) * Cst (0.5);
            H2 : constant Dual := (A2 + B) * Cst (0.5);
            Tof : constant Dual :=
              Cst (Pi) * (H1 * Sqrt (H1 / M) + H2 * Sqrt (H2 / M));
            T renames P.Transfer;
         begin
            return (Ok => True,
                    Dv1 => Out_Of (S, T.Dv1, Dv1),
                    Dv2 => Out_Of (S, T.Dv2, Dv2),
                    Dv3 => Out_Of (S, T.Dv3, Dv3),
                    Tof => Out_Of (S, T.Tof, Tof));
         end;
      end;
   end Bielliptic;

end Ricemath_Orbit.Measured_Extra;
