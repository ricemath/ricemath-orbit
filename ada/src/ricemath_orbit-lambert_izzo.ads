--  Izzo Lambert transfers with zero or more full revolutions. Port of
--  src/lambert_izzo.rs. SPARK is Off: float math is not proved.
--  Method: Izzo, Celest. Mech. Dyn. Astron. 121 (2015). No source text was
--  read; locator: missing.
with Interfaces, Ricemath_Orbit.Types;
generic
   type Real is digits <>; with package Ty is new Ricemath_Orbit.Types (Real);
package Ricemath_Orbit.Lambert_Izzo with SPARK_Mode => Off is
   subtype Revolution_Count is Interfaces.Unsigned_32;
   type Lambert_Result (Ok : Boolean := True) is record
      case Ok is when True => Value : Ty.Lambert;
         when False => Err : Error;
      end case;
   end record;
   --  Positions: L; tof: t; mu: L^3/t^2; velocities: L/t. Direction sets h_z.
   --  Errors in order: Invalid_Input r1, r2, tof, mu; No_Value for collinear
   --  positions or a result that is not finite. Accuracy falls near the
   --  parabolic transfer.
   function Lambert_Izzo
     (R1, R2 : Ty.Vector; Tof, Mu : Real; Direction : Ty.Direction)
      return Lambert_Result;
   --  Revs full revolutions, at most 65535 (else Invalid_Input revs, checked
   --  first). Right_Branch selects the root with the larger Izzo x. That is
   --  the opposite of the flag of Lambert.Lambert_Multi. Revs=0 gives
   --  Lambert_Izzo. No_Value for a time below the minimum of Revs.
   function Lambert_Izzo_Multi
     (R1, R2 : Ty.Vector; Tof, Mu : Real; Direction : Ty.Direction;
      Revs : Revolution_Count; Right_Branch : Boolean) return Lambert_Result;
end Ricemath_Orbit.Lambert_Izzo;
