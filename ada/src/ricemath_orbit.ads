--  Ricemath_Orbit: orbital mechanics, Ada 2022 port of the Rust crate.
--  This unit has no float arithmetic, so SPARK checks it.
package Ricemath_Orbit with SPARK_Mode => On, Pure is

   Version : constant String := "0.1.1";

   Max_Text : constant := 96;

   type Text is record
      Length : Natural range 0 .. Max_Text := 0;
      Data   : String (1 .. Max_Text) := (others => ' ');
   end record;
   --  A short fixed text: no allocation.

   function To_Text (S : String) return Text
     with Pre => S'Length <= Max_Text;

   function Image (T : Text) return String
     with Post => Image'Result'Length = T.Length;

   type Error_Kind is (Invalid_Input, No_Value, No_Convergence);
   --  One kind for each variant of the Rust Error enum.

   type Error (Kind : Error_Kind := No_Value) is record
      Reason : Text;
      case Kind is
         when Invalid_Input =>
            Name : Text;
         when No_Value | No_Convergence =>
            null;
      end case;
   end record;

   function Invalid_Input_Error (Name, Reason : String) return Error
     with Pre => Name'Length <= Max_Text and then Reason'Length <= Max_Text;
   function No_Value_Error (Reason : String) return Error
     with Pre => Reason'Length <= Max_Text;
   function No_Convergence_Error (Reason : String) return Error
     with Pre => Reason'Length <= Max_Text;

   function Display (E : Error) return String;
   --  The Rust Display text of the error.

end Ricemath_Orbit;
