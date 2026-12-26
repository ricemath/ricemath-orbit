with Ricemath_Orbit_Tle_Tests;
with Ricemath_Orbit_Sgp4_Tests;
with Ricemath_Orbit_Izzo_Tests;
with Ricemath_Orbit_Lambert_Tests;
with Ricemath_Orbit_Anomaly_Tests;
with Ricemath_Orbit_Part4_Tests;
with Ricemath_Orbit_Part5_Tests;
with Ricemath_Orbit_Relative_Tests;
with Ricemath_Orbit_Three_Body_Tests;
with Ricemath_Orbit_Tests;
with Ricemath_Orbit_Uncertain_Tests;

package body Ricemath_Orbit_Suite is
   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      Result : constant AUnit.Test_Suites.Access_Test_Suite :=
        new AUnit.Test_Suites.Test_Suite;
   begin
      Result.Add_Test (new Ricemath_Orbit_Tests.Test_Case);
      Result.Add_Test (new Ricemath_Orbit_Anomaly_Tests.Test_Case);
      Result.Add_Test (new Ricemath_Orbit_Part4_Tests.Test_Case);
      Result.Add_Test (new Ricemath_Orbit_Part5_Tests.Test_Case);
      Result.Add_Test (new Ricemath_Orbit_Relative_Tests.Test_Case);
      Result.Add_Test (new Ricemath_Orbit_Lambert_Tests.Test_Case);
      Result.Add_Test (new Ricemath_Orbit_Izzo_Tests.Test_Case);
      Result.Add_Test (new Ricemath_Orbit_Tle_Tests.Test_Case);
      Result.Add_Test (new Ricemath_Orbit_Sgp4_Tests.Test_Case);
      Result.Add_Test (new Ricemath_Orbit_Uncertain_Tests.Test_Case);
      Result.Add_Test (new Ricemath_Orbit_Three_Body_Tests.Test_Case);
      return Result;
   end Suite;
end Ricemath_Orbit_Suite;
