with Ada.Strings.Fixed;
with Fixture_Reader; use Fixture_Reader;
with Ricemath_Orbit.Float_Ops;

package body Replay is

   package Ops is new Ricemath_Orbit.Float_Ops (Real);

   use type Ricemath_Orbit.Error_Kind;

   function Check_Error (Want : String; Got : Outcome) return Boolean is
      Prefix : constant String := "InvalidInput:";
   begin
      if Got.Ok then
         return False;
      elsif Want'Length > Prefix'Length
        and then Want (Want'First .. Want'First + Prefix'Length - 1) = Prefix
      then
         return Got.Err.Kind = Ricemath_Orbit.Invalid_Input
           and then Ricemath_Orbit.Image (Got.Err.Name)
                    = Want (Want'First + Prefix'Length .. Want'Last);
      end if;
      if Want /= "NoValue" then
         --  A data file of tests/data/ names the input without a prefix.
         return Got.Err.Kind = Ricemath_Orbit.Invalid_Input
           and then Ricemath_Orbit.Image (Got.Err.Name) = Want;
      end if;
      return Got.Err.Kind = Ricemath_Orbit.No_Value;
   end Check_Error;

   function Num (Text : String) return Long_Float is
      Present : Boolean;
      V       : constant Long_Float := Parse (Text, Present);
   begin
      if not Present then
         raise Fixture_Error with "bad number " & Text;
      end if;
      return V;
   end Num;

   procedure Fail (R : in out Report; Text : String) is
   begin
      R.Failures := R.Failures + 1;
      if R.Failures = 1 then
         Ada.Strings.Fixed.Move (Text, R.First_Failure);
      end if;
   end Fail;

   procedure Check_Value
     (R : in out Report; Row : Field_Vectors.Vector; T : Table; Got : Real)
   is
      O      : constant Long_Float := Num (Field (Row, Col (T, "o")));
      Scale  : constant Long_Float := Num (Field (Row, Col (T, "scale")));
      K      : constant Long_Float := Num (Field (Row, Col (T, "k")));
      Y      : constant Long_Float := Long_Float (Got);
      Unit   : constant Long_Float := Long_Float (Ops.Epsilon) * Scale;
      Bound  : constant Long_Float := K * Unit;
      Dev    : constant Long_Float := abs (Y - O);
      X_Text : constant String := Field (Row, Col (T, "x"));
   begin
      if not (Dev <= Bound) and then not (Y = O) then
         Fail (R, "route O: got" & Long_Float'Image (Y) & " oracle" & Long_Float'Image (O));
      end if;
      if X_Text /= "-" then
         declare
            X  : constant Long_Float := Num (X_Text);
            Dx : constant Long_Float := abs (Y - X);
         begin
            R.X_Rows := R.X_Rows + 1;
            if not (Dx <= Bound + abs (X - O)) and then not (Y = X) then
               Fail (R, "route X: got" & Long_Float'Image (Y));
            end if;
         end;
      end if;
   end Check_Value;

   procedure Check_Row
     (R : in out Report; Row : Field_Vectors.Vector; T : Table; Got : Outcome)
   is
      Want : constant String := Field (Row, Col (T, "error"));
   begin
      R.Rows := R.Rows + 1;
                  if Want /= "-" then
                     R.Error_Rows := R.Error_Rows + 1;
                     if not Check_Error (Want, Got) then
                        Fail (R, "expected " & Want);
                     end if;
                  elsif not Got.Ok then
                     Fail (R, "unexpected error in " & Field (Row, Col (T, "function")));
                  else
                     Check_Value (R, Row, T, Got.Value);
                  end if;
   end Check_Row;

   function Run (File, Name : String; F : Call_Function) return Report is
      T      : constant Table := Read (File);
      C_Fn   : constant Natural := Col (T, "function");
      C_Var  : constant Natural := Col (T, "variant");
      C_Err  : constant Natural := Col (T, "error");
      Needed : constant array (1 .. 7) of Natural :=
        [C_Fn, C_Var, C_Err, Col (T, "o"), Col (T, "scale"), Col (T, "k"), Col (T, "x")];
      Result : Report;
   begin
      for Name_Of_Column of Needed loop
         if Name_Of_Column = 0 then
            raise Fixture_Error with File & ": a column is missing";
         end if;
      end loop;
      for Row of T.Rows loop
         if Field (Row, C_Fn) = Name then
            declare
               Args    : Real_Vectors.Vector;
               Variant : constant String := Field (Row, C_Var);
               Slash   : constant Natural := Ada.Strings.Fixed.Index (Variant, "/");
            begin
               for I in 1 .. 8 loop
                  declare
                     Index   : constant Natural :=
                       Col (T, "a" & Ada.Strings.Fixed.Trim
                              (Integer'Image (I), Ada.Strings.Left));
                     Present : Boolean := False;
                     V       : Long_Float := 0.0;
                  begin
                     if Index > 0 then
                        V := Parse (Field (Row, Index), Present);
                     end if;
                     if Present then
                        Args.Append (Real (V));
                     end if;
                  end;
               end loop;
               declare
                  Got : constant Outcome :=
                    (if Slash = 0 then F ("", Variant, Args)
                     else F (Variant (Variant'First .. Slash - 1),
                             Variant (Slash + 1 .. Variant'Last), Args));
               begin
                  Check_Row (Result, Row, T, Got);
               end;
            end;
         end if;
      end loop;
      if Result.Rows = 0 then
         raise Fixture_Error with File & ": no rows of " & Name;
      end if;
      return Result;
   end Run;

end Replay;
