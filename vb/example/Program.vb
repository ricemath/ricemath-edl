Imports System.Globalization
Imports Ricemath.Edl

Module Program
    Sub Main()
        CultureInfo.CurrentCulture = CultureInfo.InvariantCulture
        Dim rate = Edl.DescentRate(100.0, 9.80665, 1.225, 40.0)
        Console.WriteLine($"descent rate {rate:F4} m/s")
        Dim result = Edl.DescentRate(New Measured(100.0, 1), 9.80665, 1.225, 40.0)
        Console.WriteLine($"with uncertainty {result.Value:F4} +- {result.StdDev:F4} m/s")
        If result.Warning.HasValue Then
            Dim note = result.Warning.Value
            Console.WriteLine($"note {note.Kind}: {note.Input}")
        End If
        Try
            Edl.DescentRate(-100.0, 9.80665, 1.225, 40.0)
        Catch ex As EdlException
            Console.WriteLine($"error {ex.Kind}: {ex.Argument}")
        End Try
    End Sub
End Module
