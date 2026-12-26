Imports System
Imports System.Globalization
Imports RiceMath.Orbit

Module Program
    Sub Main()
        Dim h As HohmannResult = Orbit.Hohmann(6678.137, 42164.169, 398600.4418)
        Console.WriteLine(String.Format(CultureInfo.InvariantCulture,
            "dv1 = {0:F4} km/s, dv2 = {1:F4} km/s, tof = {2:F1} s", h.Dv1, h.Dv2, h.Tof))
        Try
            Orbit.Hohmann(-1.0, 2.0, 1.0)
        Catch e As OrbitException
            Console.WriteLine(e.Kind.ToString() & " " & e.Field & ": " & e.Reason)
        End Try
        Dim r As UncertainResult = Orbit.TrueFromMean(New Measured(1.0, 0.01), New Measured(0.1, 0.005))
        Console.WriteLine(String.Format(CultureInfo.InvariantCulture,
            "value = {0:F4}, std_dev = {1:F4}", r.Value, r.StdDev))
    End Sub
End Module
