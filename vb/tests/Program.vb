Imports System
Imports System.Collections.Generic
Imports System.Globalization
Imports System.IO
Imports System.Linq
Imports System.Reflection
Imports System.Text.RegularExpressions
Imports RiceMath.Orbit

' Test program for the Visual Basic page. It calls the assembly RiceMath.Orbit and compares
' with the same data files that the C# tests replay. It returns 1 when a check fails.
Module Program
    Private failures As Integer

    Function Main() As Integer
        Dim root As String = FindRoot()
        Run("numbers (Double)", Sub() Numbers(root, "values.tsv", False))
        Run("numbers (Single)", Sub() Numbers(root, "values_f32.tsv", True))
        Run("array and record", Sub() ArrayRecord(root))
        Run("record", Sub() Records(root))
        Run("measured number", Sub() MeasuredNumber(root))
        Run("rejected input", AddressOf Rejected)
        Run("page names", Sub() PageNames(root))
        Console.WriteLine(If(failures = 0, "Visual Basic tests OK", "Visual Basic tests FAILED: " & failures.ToString(CultureInfo.InvariantCulture)))
        Return If(failures = 0, 0, 1)
    End Function

    Private Sub Run(name As String, test As Action)
        Try
            test()
            Console.WriteLine("ok   " & name)
        Catch e As Exception
            failures += 1
            Console.WriteLine("FAIL " & name & ": " & e.Message)
        End Try
    End Sub

    Private Sub Check(ok As Boolean, message As String)
        If Not ok Then
            Throw New InvalidOperationException(message)
        End If
    End Sub

    Private Function FindRoot() As String
        Dim dir As String = AppContext.BaseDirectory
        While dir IsNot Nothing AndAlso Not File.Exists(Path.Combine(dir, "capi", "include", "ricemath_orbit.h"))
            dir = Path.GetDirectoryName(dir)
        End While
        If dir Is Nothing Then
            Throw New InvalidOperationException("The repository root was not found.")
        End If
        Return dir
    End Function

    Private Function Num(s As String) As Double
        Select Case s
            Case "inf"
                Return Double.PositiveInfinity
            Case "-inf"
                Return Double.NegativeInfinity
            Case "nan"
                Return Double.NaN
            Case Else
                Return Double.Parse(s, CultureInfo.InvariantCulture)
        End Select
    End Function

    ' Rows of a replay file of one function: columns 0 to 14 of the fixture format.
    Private Function Rows(root As String, fileName As String, [function] As String) As List(Of String())
        Dim result As New List(Of String())
        For Each line As String In File.ReadAllLines(Path.Combine(root, "tests", "fixtures", fileName))
            If line.StartsWith("#", StringComparison.Ordinal) Then
                Continue For
            End If
            Dim c As String() = line.Split(ControlChars.Tab)
            If c(0) = [function] Then
                result.Add(c)
            End If
        Next
        Return result
    End Function

    ' The bound of the C# test: k * eps * scale, plus the gap to the second oracle value.
    Private Sub Compare(got As Double, c As String(), eps As Double, where As String)
        Dim o As Double = Num(c(11))
        Dim bound As Double = Num(c(13)) * eps * Num(c(12))
        Dim diff As Double
        If c(14) <> "-" Then
            bound += Math.Abs(Num(c(14)) - o)
            diff = Math.Abs(got - Num(c(14)))
        Else
            diff = Math.Abs(got - o)
        End If
        Check(diff <= bound, "value " & got.ToString("R", CultureInfo.InvariantCulture) & " " & where)
    End Sub

    ' Numbers only, Double and Single: TrueFromEccentric.
    Private Sub Numbers(root As String, fileName As String, useSingle As Boolean)
        Dim eps As Double = If(useSingle, Math.Pow(2, -23), Math.Pow(2, -52))
        Dim n As Integer = 0
        For Each c As String() In Rows(root, fileName, "true_from_eccentric")
            Dim a As Double = Num(c(2))
            Dim e As Double = Num(c(3))
            Dim where As String = fileName & " " & String.Join(" ", c)
            If c(10) <> "-" Then
                Continue For
            End If
            Dim got As Double
            If useSingle Then
                got = Orbit.TrueFromEccentric(CSng(a), CSng(e))
            Else
                got = Orbit.TrueFromEccentric(a, e)
            End If
            Compare(got, c, eps, where)
            n += 1
        Next
        Check(n > 5, "rows " & n.ToString(CultureInfo.InvariantCulture))
    End Sub

    ' Arrays in, record out: Lambert.
    Private Sub ArrayRecord(root As String)
        Dim eps As Double = Math.Pow(2, -52)
        Dim n As Integer = 0
        For Each c As String() In Rows(root, "values.tsv", "lambert")
            If c(10) <> "-" Then
                Continue For
            End If
            Dim a As Double() = Enumerable.Range(2, 8).Select(Function(i) Num(c(i))).ToArray()
            Dim parts As String() = c(1).Split("/"c)
            Dim d As Direction = If(parts(0).StartsWith("retro", StringComparison.Ordinal), Direction.Retrograde, Direction.Prograde)
            Dim r As LambertResult = Orbit.Lambert({a(0), a(1), a(2)}, {a(3), a(4), a(5)}, a(6), a(7), d)
            Dim got As Double
            Select Case parts(1)
                Case "v1_x" : got = r.V1.X
                Case "v1_y" : got = r.V1.Y
                Case "v1_z" : got = r.V1.Z
                Case "v2_x" : got = r.V2.X
                Case "v2_y" : got = r.V2.Y
                Case "v2_z" : got = r.V2.Z
                Case Else : Continue For
            End Select
            Compare(got, c, eps, String.Join(" ", c))
            n += 1
        Next
        Check(n > 5, "rows " & n.ToString(CultureInfo.InvariantCulture))
    End Sub

    ' A record of numbers: Hohmann.
    Private Sub Records(root As String)
        Dim eps As Double = Math.Pow(2, -52)
        Dim n As Integer = 0
        For Each c As String() In Rows(root, "values.tsv", "hohmann")
            If c(10) <> "-" Then
                Continue For
            End If
            Dim h As HohmannResult = Orbit.Hohmann(Num(c(2)), Num(c(3)), Num(c(4)))
            Dim got As Double
            Select Case c(1)
                Case "dv1" : got = h.Dv1
                Case "dv2" : got = h.Dv2
                Case Else : got = h.Tof
            End Select
            Compare(got, c, eps, String.Join(" ", c))
            n += 1
        Next
        Check(n > 5, "rows " & n.ToString(CultureInfo.InvariantCulture))
    End Sub

    ' A measured number with a standard deviation: RadiusAtTrue against the reference file.
    Private Sub MeasuredNumber(root As String)
        Dim n As Integer = 0
        For Each line As String In File.ReadAllLines(Path.Combine(root, "tests", "data", "uncertain_reference.tsv"))
            If line.StartsWith("#", StringComparison.Ordinal) OrElse line.Length = 0 Then
                Continue For
            End If
            Dim f As String() = line.Split(ControlChars.Tab)
            If f(0) <> "radius_at_true" Then
                Continue For
            End If
            Dim v As Double() = f(2).Split(","c).Select(Function(x) Num(x)).ToArray()
            Dim slot As Integer = CInt(Num(f(1)))
            Dim r As UncertainResult = Orbit.RadiusAtTrue(New Measured(v(0), 0.01), New Measured(v(1), 0.01), New Measured(v(2), 0.01))
            Dim wantValue As Double = Num(f(3))
            Dim wantGrad As Double = Num(f(4))
            Check(Math.Abs(r.Value - wantValue) <= 1.0E-9 * Math.Max(1.0, Math.Abs(wantValue)), "value " & f(2))
            Check(Math.Abs(r.Gradient(slot) - wantGrad) <= 0.000001 * Math.Max(1.0, Math.Abs(wantGrad)), "gradient " & f(2))
            Check(r.StdDev > 0.0, "std_dev")
            n += 1
        Next
        Check(n >= 3, "rows " & n.ToString(CultureInfo.InvariantCulture))
    End Sub

    ' One rejected input: the exception has the kind and the field.
    Private Sub Rejected()
        Dim caught As OrbitException = Nothing
        Try
            Orbit.Hohmann(-1.0, 2.0, 1.0)
        Catch e As OrbitException
            caught = e
        End Try
        Check(caught IsNot Nothing, "no exception")
        Check(caught.Kind = ErrorKind.InvalidInput, "kind " & caught.Kind.ToString())
        Check(caught.Field = "r1", "field " & caught.Field)
        Check(caught.Argument.HasValue AndAlso caught.Argument.Value = 0, "argument")
    End Sub

    ' Each function name on the page exists in the assembly.
    Private Sub PageNames(root As String)
        Dim text As String = File.ReadAllText(Path.Combine(root, "vb", "README.md"))
        Dim names As New HashSet(Of String)(
            GetType(Orbit).GetMethods(BindingFlags.Public Or BindingFlags.Static).Select(Function(m) m.Name))
        Dim count As Integer = 0
        For Each m As Match In Regex.Matches(text, "^### (\w+)\s*$", RegexOptions.Multiline)
            Check(names.Contains(m.Groups(1).Value), "no method " & m.Groups(1).Value)
            count += 1
        Next
        Check(count > 100, "names on the page " & count.ToString(CultureInfo.InvariantCulture))
    End Sub
End Module
