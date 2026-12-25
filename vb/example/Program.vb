Imports System.Globalization
Imports RiceMath.UnitsGlue

Module Example
    Sub Main()
        Console.WriteLine("3 ft in m: " & UnitsGlue.ConvertText(3.0, "ft", "m").ToString("F4", CultureInfo.InvariantCulture))
        Console.WriteLine("32 degF in degC: " & UnitsGlue.ConvertText(32.0, "degF", "degC").ToString("F0", CultureInfo.InvariantCulture))
        Try
            UnitsGlue.ConvertText(1.0, "m", "kg")
        Catch failure As UnitsGlueException
            Console.WriteLine("Error: " & failure.Kind.ToString())
        End Try
    End Sub
End Module
