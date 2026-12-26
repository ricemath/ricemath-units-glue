Imports System.Numerics
Imports System.Reflection
Imports System.Text
Imports System.Text.RegularExpressions
Imports RiceMath.UnitsGlue

' Usage: tests <fixture_results.tsv> <repository root>. Exit code 1 on any failure.
' Each row of the file is "R", the kind, the function number, the case, the input, the output, the
' error code and the error field. The values are lists of 64-bit hexadecimal words.
Module Program
    Private Const Prefix As String = "rm_unitsglue_"

    Private Class Failed
        Inherits Exception
        Public Sub New(message As String)
            MyBase.New(message)
        End Sub
    End Class

    Private Sub Require(condition As Boolean, message As String)
        If Not condition Then Throw New Failed(message)
    End Sub

    ' Decoder of one hex word list. Words are doubles that carry whole numbers, bits or text bytes.
    Private Class Decoder
        Private ReadOnly _data As Double()
        Private ReadOnly _single As Boolean
        Private _position As Integer

        Public Sub New(hex As String, isSingle As Boolean)
            _single = isSingle
            If hex = "-" Then
                _data = New Double() {}
            Else
                _data = hex.Split(","c).Select(Function(w) BitConverter.UInt64BitsToDouble(Convert.ToUInt64(w, 16))).ToArray()
            End If
        End Sub

        Private Function NextWord() As Double
            Dim word As Double = _data(_position)
            _position += 1
            Return word
        End Function

        Private Function Whole() As Integer
            Return CInt(NextWord())
        End Function

        Private Function Big() As BigInteger
            Dim total As BigInteger = BigInteger.Zero
            For i As Integer = 0 To 3
                total += New BigInteger(CLng(NextWord())) << (32 * i)
            Next
            If total >= (BigInteger.One << 127) Then total -= (BigInteger.One << 128)
            Return total
        End Function

        Private Function Rat() As Rational
            Dim numerator As BigInteger = Big()
            Return New Rational(numerator, Big())
        End Function

        Private Function Dim7() As Dimension
            Dim a As Integer = Whole(), b As Integer = Whole(), c As Integer = Whole(), d As Integer = Whole()
            Dim e As Integer = Whole(), f As Integer = Whole(), g As Integer = Whole()
            Return New Dimension(a, b, c, d, e, f, g)
        End Function

        Public Function ReadUnit() As Unit
            Dim d As Dimension = Dim7()
            Dim pi As Integer = Whole()
            Dim factor As Rational = Rat()
            Dim offset As Rational = Rat()
            Return New Unit(d, pi, factor, offset, NextWord())
        End Function

        Public Function ReadText(prefixed As Boolean) As String
            Dim count As Integer = If(prefixed, Whole(), _data.Length - _position)
            Dim bytes(count - 1) As Byte
            For i As Integer = 0 To count - 1
                bytes(i) = CByte(NextWord())
            Next
            Return Encoding.UTF8.GetString(bytes)
        End Function

        Public Function ReadNumber() As Double
            Return NextWord()
        End Function

        Public Function ReadWhole() As Integer
            Return Whole()
        End Function

        Public Function ReadArgument() As Argument
            Dim role As Integer = Whole()
            Dim u As Unit = ReadUnit()
            Dim k As String = ReadText(True), f As String = ReadText(True), v As String = ReadText(True)
            Dim n As String = ReadText(True), s As String = ReadText(True), e As String = ReadText(True)
            Return New Argument(k, f, v, n, s, e, role, u)
        End Function

        Public Function ReadArguments() As List(Of Argument)
            Dim count As Integer = Whole()
            Dim rows As New List(Of Argument)()
            For i As Integer = 1 To count
                rows.Add(ReadArgument())
            Next
            Return rows
        End Function

        Public Sub Finished()
            Require(_position = _data.Length, "Unconsumed replay data")
        End Sub
    End Class

    Private ReadOnly Counts As New Dictionary(Of String, Integer)()

    ' One checked row. The form names the kind of value that the Visual Basic call gives back.
    Private Sub CheckRow(form As String, c As String())
        Dim code As Integer = Integer.Parse(c(6))
        Dim isSingle As Boolean = (c(1) = "f32")
        Dim fn As Integer = Integer.Parse(c(2))
        Dim input As New Decoder(c(4), isSingle)
        Try
            Dim expected As New Decoder(c(5), isSingle)
            Select Case form
                Case "number"
                    Dim value As Double = input.ReadNumber()
                    Dim fromText As String = input.ReadText(True)
                    Dim toText As String = input.ReadText(False)
                    Dim actual As Double = UnitsGlue.ConvertText(value, fromText, toText)
                    Require(code = 0, "Expected C error " & code.ToString())
                    Require(actual.Equals(expected.ReadNumber()), "ConvertText Double differs")
                Case "single"
                    Dim value As Single = CSng(input.ReadNumber())
                    Dim fromText As String = input.ReadText(True)
                    Dim toText As String = input.ReadText(False)
                    Dim actual As Single = UnitsGlue.ConvertText(value, fromText, toText)
                    Require(code = 0, "Expected C error " & code.ToString())
                    Require(actual.Equals(CSng(expected.ReadNumber())), "ConvertText Single differs")
                Case "array"
                    Dim k As String = input.ReadText(True), f As String = input.ReadText(True), v As String = input.ReadText(False)
                    Dim actual As IReadOnlyList(Of Argument) = UnitsGlue.Arguments(k, f, v)
                    Require(code = 0, "Expected C error " & code.ToString())
                    Dim rows As List(Of Argument) = expected.ReadArguments()
                    Require(actual.Count = rows.Count, "Arguments count differs")
                    For i As Integer = 0 To rows.Count - 1
                        Require(actual(i).Equals(rows(i)), "Argument row " & i.ToString() & " differs")
                    Next
                Case "structure"
                    Dim actual As Unit = UnitsGlue.ParseUnit(input.ReadText(False))
                    Require(code = 0, "Expected C error " & code.ToString())
                    Require(actual.Equals(expected.ReadUnit()), "ParseUnit differs")
                Case Else
                    Throw New Failed("Unknown form " & form)
            End Select
        Catch problem As UnitsGlueException
            Require(code <> 0, "Unexpected C error " & problem.Message)
            Require(CInt(problem.Kind) = (code And 255), "Error kind differs: " & problem.Message)
            Dim field As String = If(c(7) = "-", "", c(7))
            Require(problem.Detail.Field = field, "Error field differs: " & problem.Message)
            form = "error"
        End Try
        Counts(form) = If(Counts.ContainsKey(form), Counts(form), 0) + 1
    End Sub

    Private Function FormOf(c As String()) As String
        Dim fn As Integer = Integer.Parse(c(2))
        Select Case c(1) & ":" & fn.ToString()
            Case "f64:13" : Return "number"
            Case "f32:13" : Return "single"
            Case "exact:14" : Return "array"
            Case "exact:12" : Return "structure"
            Case Else : Return ""
        End Select
    End Function

    Private Sub Replay(path As String)
        Dim lines As String() = IO.File.ReadAllLines(path)
        For Each line As String In lines
            If Not line.StartsWith("R" & vbTab, StringComparison.Ordinal) Then Continue For
            Dim c As String() = line.Split(vbTab(0))
            Dim form As String = FormOf(c)
            If form = "" Then Continue For
            Try
                CheckRow(form, c)
            Catch problem As Failed
                Throw New Failed(c(1) & " function " & c(2) & " case " & c(3) & ": " & problem.Message)
            End Try
        Next
        For Each form As String In New String() {"number", "single", "array", "structure", "error"}
            Require(Counts.ContainsKey(form) AndAlso Counts(form) > 0, "No replay row for the form " & form)
        Next
        Console.WriteLine("Visual Basic replay: " & Counts.Values.Sum().ToString() & " rows, forms " & String.Join(", ", Counts.Keys.OrderBy(Function(k) k)))
    End Sub

    ' The error of a rejected call has a kind and the fields, and the process goes on.
    Private Sub RejectedInput()
        Dim seen As Boolean = False
        Try
            UnitsGlue.ConvertText(1.0, "m", "kg")
        Catch problem As UnitsGlueException
            seen = True
            Require(problem.Kind = ErrorKind.DimensionMismatch, "Kind is " & problem.Kind.ToString())
            Require(Not problem.Detail Is Nothing, "No detail")
            Require(Not problem.Detail.Field Is Nothing AndAlso Not problem.Detail.Reason Is Nothing, "The fields are missing")
            Require(problem.Message.Contains("DimensionMismatch"), "Message has no kind")
        End Try
        Require(seen, "The call did not fail")
        Require(UnitsGlue.ConvertText(3.0, "ft", "m") > 0.9, "The library does not work after an error")
    End Sub

    ' The bulk column call works from Visual Basic: the id, the shape, a bad row and the error codes.
    Private Sub BulkCall()
        Dim id As UInteger = CUInt(UnitsGlue.BulkFind("convert"))
        Require(UnitsGlue.BulkFind("none") = -1, "An unknown name has an id")
        Require(UnitsGlue.BulkShape(id) = 3 + 256, "The shape is " & UnitsGlue.BulkShape(id).ToString())
        Dim values As Double() = {1.0, 2.5, Double.NaN}
        Dim output As Double() = New Double(2) {}
        Dim status As Integer() = New Integer(2) {}
        Dim zero As Double() = New Double() {0.0}
        Dim code As Integer = UnitsGlue.CallBatch(id, New Double()() {values, zero, zero}, New Double()() {output}, status)
        Require(code = 0, "The call returned " & code.ToString())
        Require(output(0) = 1.0 AndAlso output(1) = 2.5, "The good rows changed")
        Require(status(0) = 0 AndAlso status(1) = 0, "A good row has a code")
        Require(status(2) = 1 AndAlso Double.IsNaN(output(2)), "The bad row is not NaN with code 1")
        Require(UnitsGlue.CallBatch(99UI, New Double()() {}, New Double()() {}, New Integer() {}) = -1, "An unknown function is not -1")
        Dim two As Double() = New Double(1) {}
        Require(UnitsGlue.CallBatch(id, New Double()() {values, zero, zero}, New Double()() {two}, New Integer(1) {}) = -4, "A column of a wrong length is not -4")
    End Sub

    ' Each function name in the table of vb/README.md is a method of the assembly,
    ' and each header function of the C library has a method.
    Private Sub PageNames(root As String)
        Dim methods As HashSet(Of String) = GetType(UnitsGlue).GetMethods(BindingFlags.Public Or BindingFlags.Static).Select(Function(m) m.Name).ToHashSet()
        Dim page As String = IO.File.ReadAllText(IO.Path.Combine(root, "vb/README.md"))
        Dim names As List(Of String) = Regex.Matches(page, "^\| `(\w+)` \|", RegexOptions.Multiline).Select(Function(m) m.Groups(1).Value).ToList()
        Require(names.Count > 0, "No function name on the page")
        For Each name As String In names
            Require(methods.Contains(name), "The page names " & name & ", the assembly has no such method")
        Next
        Dim header As String = IO.File.ReadAllText(IO.Path.Combine(root, "capi/include/ricemath_unitsglue.h"))
        Dim found As List(Of String) = Regex.Matches(header, "\b" & Prefix & "(\w+)\(").Select(Function(m) m.Groups(1).Value).Distinct().ToList()
        Require(found.Count > 0, "No function in the C header")
        Dim pageSet As HashSet(Of String) = names.Select(Function(n) n.ToLowerInvariant()).ToHashSet()
        For Each m As Match In Regex.Matches(page, "^Unavailable: `" & Prefix & "(\w+)`", RegexOptions.Multiline)
            pageSet.Add(m.Groups(1).Value.Replace("_", ""))
        Next
        For Each bare As String In found
            Dim stem As String = If(bare.EndsWith("_f32", StringComparison.Ordinal), bare.Substring(0, bare.Length - 4), bare)
            Dim flat As String = stem.Replace("_", "")
            Dim reason As Boolean = flat = "errorkind" OrElse flat = "errorkindname" OrElse flat = "version"
            Require(reason OrElse pageSet.Contains(flat), "The page does not list the C function " & bare)
        Next
    End Sub

    Private Sub RunTest(name As String, test As Action, ByRef failures As Integer)
        Try
            test()
            Console.WriteLine("ok   " & name)
        Catch problem As Exception
            failures += 1
            Console.WriteLine("FAIL " & name & ": " & problem.Message)
        End Try
    End Sub

    Function Main(args As String()) As Integer
        If args.Length <> 2 Then
            Console.Error.WriteLine("usage: tests <fixture_results.tsv> <repository root>")
            Return 2
        End If
        Dim failures As Integer = 0
        RunTest("replay: number, Single, array, structure and error", Sub() Replay(args(0)), failures)
        RunTest("a rejected input gives a Visual Basic error", AddressOf RejectedInput, failures)
        RunTest("the bulk column call works", AddressOf BulkCall, failures)
        RunTest("each function name of the page is in the assembly", Sub() PageNames(args(1)), failures)
        Return If(failures = 0, 0, 1)
    End Function
End Module
