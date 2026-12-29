Imports System.Globalization
Imports System.IO
Imports System.Linq
Imports System.Reflection
Imports System.Text.RegularExpressions
Imports Ricemath.Edl

Module Program
    Private Sub Check(ok As Boolean, message As String)
        If Not ok Then Throw New InvalidOperationException(message)
    End Sub

    Private Function Numbers(text As String) As Double()
        Return text.Split(","c).Select(Function(x) Double.Parse(x, CultureInfo.InvariantCulture)).ToArray()
    End Function

    Private Function Rows(root As String, file As String, name As String) As String()()
        Return IO.File.ReadLines(Path.Combine(root, "tests", "data", file & ".tsv")).
            Select(Function(line) line.Split(ControlChars.Tab)).
            Where(Function(cols) cols(0) = name).ToArray()
    End Function

    Private Sub Near(actual As Double, expected As Double, label As String)
        ' The tolerance is the one in the C# Replay test.
        Check(Double.IsFinite(actual) AndAlso
              Math.Abs(actual - expected) <= Math.Abs(expected) * 1.0E-12 + 1.0E-300, label)
    End Sub

    Private Sub ReplayForms(root As String)
        Dim rowsOfRate = Rows(root, "parachute", "descent_rate")
        Check(rowsOfRate.Length > 1, "descent rate reference rows are missing")
        Dim mass As New List(Of Double)
        Dim gravity As New List(Of Double)
        Dim density As New List(Of Double)
        Dim area As New List(Of Double)
        For Each row In rowsOfRate
            Dim x = Numbers(row(1))
            Near(Edl.DescentRate(x(0), x(1), x(2), x(3)), Numbers(row(2))(0), "Double replay")
            mass.Add(x(0))
            gravity.Add(x(1))
            density.Add(x(2))
            area.Add(x(3))
        Next
        Dim batch = Edl.DescentRateBatch(mass.ToArray(), gravity.ToArray(), density.ToArray(), area.ToArray())
        Check(batch.Length = rowsOfRate.Length, "batch length")
        For i = 0 To batch.Length - 1
            Near(batch(i), Numbers(rowsOfRate(i)(2))(0), "array replay")
        Next
        Check(Edl.DescentRateBatch(Array.Empty(Of Double)(), Array.Empty(Of Double)(),
                                  Array.Empty(Of Double)(), Array.Empty(Of Double)()).Length = 0, "empty batch")
        ExpectError(Sub() Edl.DescentRateBatch(mass.ToArray(), Array.Empty(Of Double)(),
                                              density.ToArray(), area.ToArray()), "LengthMismatch", "")
        Check(Not GetType(Edl).GetMethods().Any(Function(m) m.GetParameters().
              Any(Function(p) p.ParameterType = GetType(Single))), "review new Single forms")

        Dim canopyRows = Rows(root, "parachute", "canopy_diameter")
        Check(canopyRows.Length > 0, "canopy reference rows are missing")
        For Each row In canopyRows
            Dim x = Numbers(row(1))
            Dim gradient = Numbers(row(3))
            Dim sd = Math.Abs(x(0)) / 100
            Dim result = Edl.CanopyDiameter(New Measured(x(0), sd), New Measured(x(1), 0))
            Near(result.Value, Numbers(row(2))(0), "measured value replay")
            Near(result.StdDev, Math.Abs(gradient(0) * sd), "measured standard deviation replay")
            Check(Not result.Warning.HasValue, "ordinary result has no note")
            Dim exact = Edl.CanopyDiameter(New Measured(x(0), 0), New Measured(x(1), 0))
            Check(exact.StdDev = 0, "exact inputs give zero standard deviation")
            Dim warning = Edl.CanopyDiameter(New Measured(x(0), x(0)), New Measured(x(1), 0)).Warning
            Check(warning.HasValue AndAlso warning.Value.Kind = "NearLimit" AndAlso
                  warning.Value.Input = "drag_area", "near limit note names its input")
        Next
        For Each part In {"re", "im"}
            Dim complexRows = Rows(root, "plasma", "plasma_refractive_index_" & part)
            Check(complexRows.Length > 0, "complex reference rows are missing")
            For Each row In complexRows
                Dim x = Numbers(row(1))
                Dim result = Edl.PlasmaRefractiveIndex(x(0), x(1), x(2))
                Near(If(part = "re", result.Real, result.Imaginary), Numbers(row(2))(0), "structure replay " & part)
            Next
        Next
        Console.WriteLine("PASS ReplayForms: Double, arrays, structure and measured numbers")
    End Sub

    Private Sub ExpectError(callFunction As Action, kind As String, field As String)
        Try
            callFunction()
        Catch ex As EdlException
            Check(ex.Kind = kind AndAlso ex.Argument = field AndAlso ex.Reason.Length > 0,
                  $"expected error {kind}, {field}, with a reason; got {ex.Kind}, {ex.Argument}, {ex.Reason}")
            Return
        End Try
        Throw New InvalidOperationException("expected EdlException")
    End Sub

    Private Sub RejectedInput(root As String)
        Dim x = Numbers(Rows(root, "parachute", "descent_rate")(0)(1))
        ExpectError(Sub() Edl.DescentRate(-x(0), x(1), x(2), x(3)), "OutOfRange", "mass")
        ' Nonfinite inputs are OutOfRange; NotFinite is for calculation overflow.
        ExpectError(Sub() Edl.DescentRate(Double.NaN, x(1), x(2), x(3)), "OutOfRange", "mass")
        Console.WriteLine("PASS RejectedInput: exception kind, field and reason")
    End Sub

    Private Sub PageFunctions(root As String)
        Dim page = File.ReadAllText(Path.Combine(root, "vb", "README.md"))
        Check(Not page.Contains("<!-- package: in preparation -->"), "page is complete")
        Dim pages As New List(Of String) From {page}
        If page.Contains("../csharp/README.md#functions") Then
            Dim csharp = File.ReadAllText(Path.Combine(root, "csharp", "README.md"))
            Dim functions = csharp.Split("## Functions", StringSplitOptions.None)(1).
                Split("## Release notes", StringSplitOptions.None)(0)
            ' The table names functions; prose also shows generic Edl.Name(...) notation.
            pages.Add(String.Join(ControlChars.Lf, functions.Split(ControlChars.Lf).
                                 Where(Function(line) line.StartsWith("|", StringComparison.Ordinal))))
        End If
        Dim count = 0
        For Each pageText As String In pages
            ' Exclude assembly and project paths such as Ricemath.Edl.csproj.
            For Each match As Match In Regex.Matches(pageText, "(?<![\w./])Edl\.(\w+)")
                Check(GetType(Edl).GetMethods(BindingFlags.Public Or BindingFlags.Static).
                      Any(Function(m) m.Name = match.Groups(1).Value), "page function " & match.Value)
                count += 1
            Next
        Next
        Check(count > 0, "page names no functions")
        Console.WriteLine($"PASS PageFunctions: {count} function names exist in the assembly")
    End Sub

    Function Main(args As String()) As Integer
        Try
            CultureInfo.CurrentCulture = CultureInfo.InvariantCulture
            Check(args.Length = 1, "pass the repository root")
            ReplayForms(args(0))
            RejectedInput(args(0))
            PageFunctions(args(0))
            Return 0
        Catch ex As Exception
            Console.Error.WriteLine(ex)
            Return 1
        End Try
    End Function
End Module
