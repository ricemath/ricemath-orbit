with Ricemath_Orbit.Float_Ops;

package body Ricemath_Orbit.Uncertain with SPARK_Mode => Off is

   package Ops is new Ricemath_Orbit.Float_Ops (Real);

   Bad_Deriv : constant String := "the derivative is not finite";
   Bad_Dev   : constant String := "the deviation is not finite";

   function Identity return Correlation is
      R : Correlation := [others => [others => 0.0]];
   begin
      for I in 1 .. Max_Inputs loop
         R (I, I) := 1.0;
      end loop;
      return R;
   end Identity;

   function Valid_Std_Dev (S : Real) return Boolean is
     (Ops.Is_Finite (S) and then S >= 0.0);

   function Image (N : Note) return String is
     (case N.Kind is
         when None        => "",
         when Near_Limit  => "near_limit: " & Image (N.Info),
         when Unavailable => "unavailable: " & Image (N.Info));

   function Is_Available (O : Output) return Boolean is
     (O.Info.Kind /= Unavailable);

   function Value (O : Output) return Real is
   begin
      if not Is_Available (O) then
         raise Unavailable_Error with Image (O.Info);
      end if;
      return O.Val;
   end Value;

   function Std_Dev (O : Output) return Real is
   begin
      if not Is_Available (O) then
         raise Unavailable_Error with Image (O.Info);
      end if;
      return O.Dev;
   end Std_Dev;

   function Note_Of (O : Output) return Note is (O.Info);

   function Image (O : Output) return String is
     (if not Is_Available (O) then "NaN (" & Image (O.Info) & ")"
      elsif O.Info.Kind = None
      then Real'Image (O.Val) & " +/-" & Real'Image (O.Dev)
      else Real'Image (O.Val) & " +/-" & Real'Image (O.Dev)
           & " (" & Image (O.Info) & ")");

   function Unavailable_Output (Reason : String) return Output is
   begin
      return (Val  => Ops.NaN,
              Dev  => Ops.NaN,
              Info => (Kind => Unavailable,
                       Info => To_Text (Reason (Reason'First ..
                         Reason'First
                         + Natural'Min (Reason'Length, Max_Text) - 1))));
   end Unavailable_Output;

   function Variance_Std_Dev (S : Input_Set; G : Gradient) return Real is
      V : Long_Long_Float := 0.0;
   begin
      for I in 1 .. S.Count loop
         for J in 1 .. S.Count loop
            V := V + Long_Long_Float (G (I)) * Long_Long_Float (S.Std_Dev (I))
              * Long_Long_Float (G (J)) * Long_Long_Float (S.Std_Dev (J))
              * Long_Long_Float (S.Corr (I, J));
         end loop;
      end loop;
      if V > 0.0 then
         return Ops.Sqrt (Real (V));
      end if;
      return 0.0;
   end Variance_Std_Dev;

   function Bad_Correlation
     (S : Input_Set; Reason : out Text) return Boolean is
      Tol : constant Long_Long_Float := 1000.0 * Long_Long_Float (Ops.Epsilon);
      N   : constant Natural := S.Count;
      L   : array (1 .. Max_Inputs, 1 .. Max_Inputs) of Long_Long_Float :=
        [others => [others => 0.0]];
      D, Piv, Sum : Long_Long_Float;
   begin
      for I in 1 .. N loop
         for J in 1 .. N loop
            if not Ops.Is_Finite (S.Corr (I, J)) then
               Reason := To_Text ("is not finite");
               return True;
            elsif S.Corr (I, J) /= S.Corr (J, I) then
               Reason := To_Text ("is not symmetric");
               return True;
            end if;
         end loop;
         if S.Corr (I, I) /= 1.0 then
            Reason := To_Text ("has a diagonal other than 1");
            return True;
         end if;
      end loop;
      Reason := To_Text ("is not positive semidefinite");
      for J in 1 .. N loop
         D := 1.0;
         for K in 1 .. J - 1 loop
            D := D - L (J, K) * L (J, K);
         end loop;
         if D < -Tol then
            return True;
         end if;
         Piv := (if D > Tol
                 then Long_Long_Float (Ops.Sqrt (Real (D))) else 0.0);
         for I in J + 1 .. N loop
            Sum := Long_Long_Float (S.Corr (I, J));
            for K in 1 .. J - 1 loop
               Sum := Sum - L (I, K) * L (J, K);
            end loop;
            if Piv > 0.0 then
               L (I, J) := Sum / Piv;
            elsif abs Sum > Long_Long_Float (Ops.Sqrt (Real (Tol))) then
               return True;
            end if;
         end loop;
         L (J, J) := Piv;
      end loop;
      return False;
   end Bad_Correlation;

   function Check (S : Input_Set) return Propagated is
      Warn   : Note;
      Reason : Text;
      W      : Real;
   begin
      for I in 1 .. S.Count loop
         if not Valid_Std_Dev (S.Std_Dev (I)) then
            return (Ok => False,
                    Err => Invalid_Input_Error
                      ("std_dev", "of input " & Image (S.Names (I))
                       & " is negative, infinite or NaN"));
         end if;
      end loop;
      if Bad_Correlation (S, Reason) then
         return (Ok => False,
                 Err => Invalid_Input_Error
                   ("correlation", "matrix " & Image (Reason)));
      end if;
      for I in 1 .. S.Count loop
         declare
            V  : constant Real := S.Values (I);
            Rg : constant Range_Limit := S.Ranges (I);
         begin
            if Ops.Is_NaN (V) or else (Rg.Has_Lo and then V < Rg.Lo)
              or else (Rg.Has_Hi and then V >= Rg.Hi)
            then
               return (Ok => False,
                       Err => Invalid_Input_Error
                         (Image (S.Names (I)), "outside the valid range"));
            end if;
            W := 2.0 * S.Std_Dev (I);
            if Warn.Kind = None
              and then ((Rg.Has_Lo and then V - W < Rg.Lo)
                        or else (Rg.Has_Hi and then V + W >= Rg.Hi))
            then
               Warn := (Kind => Near_Limit, Info => S.Names (I));
            end if;
         end;
      end loop;
      return (Ok => True, Item => (Val => 0.0, Dev => 0.0, Info => Warn),
              Grad => [others => 0.0], Count => S.Count);
   end Check;

   function Make
     (Plain : Real; G : Gradient; S : Input_Set; Warn : Note)
      return Propagated
   is
      U : constant Real := Variance_Std_Dev (S, G);
      Used : Gradient := G;
   begin
      for I in 1 .. S.Count loop
         if not Ops.Is_Finite (G (I)) then
            return (Ok => True,
                    Item => Unavailable_Output (Bad_Deriv),
                    Grad => [others => 0.0], Count => S.Count);
         end if;
      end loop;
      if not Ops.Is_Finite (U) then
         return (Ok => True,
                 Item => Unavailable_Output (Bad_Dev),
                 Grad => [others => 0.0], Count => S.Count);
      end if;
      for I in S.Count + 1 .. Max_Inputs loop
         Used (I) := 0.0;
      end loop;
      return (Ok => True, Item => (Val => Plain, Dev => U, Info => Warn),
              Grad => Used, Count => S.Count);
   end Make;

   function Make_With_Seams
     (Plain : Real; Seams : Seam_Array; Grad_Of : not null Gradient_Function;
      S : Input_Set; Warn : Note) return Propagated
   is
      Sides    : Side_Array (Seams'Range);
      Near     : array (Seams'Range) of Boolean := [others => False];
      N_Near   : Natural := 0;
      Trial    : Side_Array (Seams'Range);
      Best     : Gradient := [others => 0.0];
      Best_U   : Real := -1.0;
      Have     : Boolean := False;
      Step     : Real := 0.0;
      U        : Real;
      G        : Gradient;
      Note_Out : Note := Warn;
      First    : Text;
      Have_First : Boolean := False;
   begin
      for I in Seams'Range loop
         Sides (I) := Seams (I).Side;
         if Seams (I).Distance <= 2.0 * Seams (I).Std_Dev then
            Near (I) := True;
            N_Near := N_Near + 1;
            if not Have_First then
               First := Seams (I).Name;
               Have_First := True;
            end if;
         end if;
      end loop;
      for Mask in 0 .. 2 ** N_Near - 1 loop
         Trial := Sides;
         declare
            B : Natural := 0;
         begin
            for I in Seams'Range loop
               if Near (I) then
                  Trial (I) := (if (Mask / 2 ** B) mod 2 = 1 then 1 else -1);
                  B := B + 1;
               end if;
            end loop;
         end;
         G := Grad_Of (Trial);
         for I in 1 .. S.Count loop
            if not Ops.Is_Finite (G (I)) then
               return (Ok => True,
                       Item => Unavailable_Output (Bad_Deriv),
                       Grad => [others => 0.0], Count => S.Count);
            end if;
         end loop;
         U := Variance_Std_Dev (S, G);
         if not Have or else U > Best_U or else Ops.Is_NaN (U) then
            Best := G;
            Best_U := U;
            Have := True;
         end if;
      end loop;
      U := Best_U;
      if not Ops.Is_Finite (U) then
         return (Ok => True,
                 Item => Unavailable_Output (Bad_Dev),
                 Grad => [others => 0.0], Count => S.Count);
      end if;
      if N_Near > 0 then
         for I in Seams'Range loop
            if Near (I) then
               Step := Ops.F_Max (Step, Ops.Abs_Of (Seams (I).Step));
            end if;
         end loop;
         if Step > 0.01 * U then
            return (Ok => True,
                    Item => Unavailable_Output
                      ("the output jumps within 2 standard deviations of "
                       & Image (First)),
                    Grad => [others => 0.0], Count => S.Count);
         end if;
         if Note_Out.Kind = None then
            Note_Out := (Kind => Near_Limit, Info => First);
         end if;
         if U > 0.0 then
            for I in Best'Range loop
               Best (I) := Best (I) * ((U + Step) / U);
            end loop;
         end if;
         U := U + Step;
      end if;
      for I in S.Count + 1 .. Max_Inputs loop
         Best (I) := 0.0;
      end loop;
      return (Ok => True, Item => (Val => Plain, Dev => U, Info => Note_Out),
              Grad => Best, Count => S.Count);
   end Make_With_Seams;

end Ricemath_Orbit.Uncertain;
