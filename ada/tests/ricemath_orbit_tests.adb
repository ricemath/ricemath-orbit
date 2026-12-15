with AUnit.Assertions; use AUnit.Assertions;
with Ricemath_Orbit;
with Ricemath_Orbit.Types;

package body Ricemath_Orbit_Tests is

   package Float_Types is new Ricemath_Orbit.Types (Float);
   package Long_Types is new Ricemath_Orbit.Types (Long_Float);

   procedure Test_Version (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Assert (Ricemath_Orbit.Version = "0.1.2", "Version equals Cargo.toml");
   end Test_Version;

   procedure Test_Error_Texts (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Assert
        (Ricemath_Orbit.Display
           (Ricemath_Orbit.Invalid_Input_Error ("e", "must be finite"))
         = "invalid input e: must be finite", "InvalidInput text");
      Assert
        (Ricemath_Orbit.Display (Ricemath_Orbit.No_Value_Error ("x"))
         = "no value: x", "NoValue text");
      Assert
        (Ricemath_Orbit.Display (Ricemath_Orbit.No_Convergence_Error ("x"))
         = "no convergence: x", "NoConvergence text");
   end Test_Error_Texts;

   procedure Test_Types (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      F : constant Float_Types.State := (others => <>);
      L : constant Long_Types.State := (others => <>);
   begin
      Assert (F.R (1) = 0.0 and then L.V (3) = 0.0,
              "default state is zero for both float types");
   end Test_Types;

   overriding procedure Register_Tests (T : in out Test_Case) is
   begin
      AUnit.Test_Cases.Registration.Register_Routine (T, Test_Version'Access, "Version");
      AUnit.Test_Cases.Registration.Register_Routine (T, Test_Error_Texts'Access, "Error texts");
      AUnit.Test_Cases.Registration.Register_Routine (T, Test_Types'Access, "Types, Float and Long_Float");
   end Register_Tests;

   overriding function Name (T : Test_Case) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Ricemath_Orbit");
   end Name;

end Ricemath_Orbit_Tests;
