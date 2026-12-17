with Ada.Text_IO;
with Replay;

package body Part5_Replay is

   package R is new Replay (Real);

   Which : Positive := 1;
   --  The function that the callback calls (test code, one task).

   function Ok (V : Real) return R.Outcome is (Ok => True, Value => V);

   function Conv (X : S.Result) return R.Outcome is
     (if X.Ok then Ok (X.Value) else (Ok => False, Err => X.Err));

   function Field_Of (F : String; V : Ty.State) return R.Outcome is
     (if F = "r_x" then Ok (V.R (1)) elsif F = "r_y" then Ok (V.R (2))
      elsif F = "r_z" then Ok (V.R (3)) elsif F = "v_x" then Ok (V.V (1))
      elsif F = "v_y" then Ok (V.V (2)) else Ok (V.V (3)));

   function Field_Of (F : String; V : Ty.Classical) return R.Outcome is
     (if F = "p" then Ok (V.P) elsif F = "e" then Ok (V.E)
      elsif F = "i" then Ok (V.I) elsif F = "raan" then Ok (V.Raan)
      elsif F = "argp" then Ok (V.Argp) else Ok (V.Nu));

   function Call
     (O, F : String; A : R.Real_Vectors.Vector) return R.Outcome
   is
      pragma Unreferenced (O);
      function P (I : Positive) return Real is (A.Element (I));
   begin
      case Which is
         when 1 => return Conv (S.Stumpff_C2 (P (1)));
         when 2 => return Conv (S.Stumpff_C3 (P (1)));
         when 3 =>
            declare
               Z : constant C.State_Result := C.Classical_To_State
                 ((P => P (1), E => P (2), I => P (3), Raan => P (4),
                   Argp => P (5), Nu => P (6)), P (7));
            begin
               return (if Z.Ok then Field_Of (F, Z.Value)
                       else (Ok => False, Err => Z.Err));
            end;
         when others =>
            declare
               Z : constant C.Classical_Result := C.State_To_Classical
                 ((R => [P (1), P (2), P (3)], V => [P (4), P (5), P (6)]),
                  P (7));
            begin
               return (if Z.Ok then Field_Of (F, Z.Value)
                       else (Ok => False, Err => Z.Err));
            end;
      end case;
   end Call;

   function Run_All (Values : String) return Natural is
      Total : Natural := 0;

      procedure Go (Name : String; N : Positive) is
         Z : R.Report;
      begin
         Which := N;
         Z := R.Run (Values, Name, Call'Access);
         Total := Total + Z.Failures;
         if Z.Failures > 0 then
            Ada.Text_IO.Put_Line
              (Name & ":" & Natural'Image (Z.Failures) & " failed, first: "
               & Z.First_Failure);
         end if;
      end Go;
   begin
      Go ("stumpff_c2", 1);
      Go ("stumpff_c3", 2);
      Go ("classical_to_state", 3);
      Go ("state_to_classical", 4);
      return Total;
   end Run_All;

end Part5_Replay;
