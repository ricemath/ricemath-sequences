Imports System
Imports System.Collections.Generic
Imports System.IO
Imports System.Numerics
Imports System.Reflection
Imports System.Text
Imports RiceMath.Sequences

' A plain test program. It calls the C# assembly from Visual Basic and replays the
' shared table of exact results. Every result is an exact integer, so there is no tolerance.
Module Program
    Private failures As Integer
    Private rowsRun As Integer

    Private Sub Fail(message As String)
        failures += 1
        If failures <= 20 Then Console.Error.WriteLine("FAIL: " & message)
    End Sub

    Private Sub Same(want As String, got As String, what As String)
        If want <> got Then Fail(what & ": want " & want & ", got " & got)
    End Sub

    Private Function Root() As String
        Dim dir As String = AppContext.BaseDirectory
        While dir IsNot Nothing AndAlso Not File.Exists(Path.Combine(dir, "capi", "include", "ricemath_sequences.h"))
            dir = Path.GetDirectoryName(dir)
        End While
        If dir Is Nothing Then Throw New InvalidOperationException("repository root not found")
        Return dir
    End Function

    Private Function Text(Of T)(values As IEnumerable(Of T)) As String
        Return "[" & String.Join(",", values) & "]"
    End Function

    ' One call of each form: numbers only, array, optional number, and a transform with 128-bit numbers.
    Private Function CallFunction(fn As String, args As String) As String
        Dim a As String() = args.Split(";"c)
        Select Case fn
            Case "totient" : Return Sequences.Totient(ULong.Parse(a(0))).ToString()
            Case "mobius" : Return Sequences.Mobius(ULong.Parse(a(0))).ToString()
            Case "fibonacci" : Return Sequences.Fibonacci(UInteger.Parse(a(0))).ToString()
            Case "binomial" : Return Sequences.Binomial(ULong.Parse(a(0)), ULong.Parse(a(1))).ToString()
            Case "fibonacci_into" : Return Text(Sequences.FibonacciInto(Integer.Parse(a(0))))
            Case "primes_into" : Return Text(Sequences.PrimesInto(Integer.Parse(a(0))))
            Case "fibonacci_index"
                Dim r As UInteger? = Sequences.FibonacciIndex(UInt128.Parse(a(0)))
                Return If(r.HasValue, r.Value.ToString(), "none")
            Case Else : Return Nothing
        End Select
    End Function

    Private Function Fits(fn As String, args As String) As Boolean
        For Each s As String In args.Split(";"c)
            Dim v As BigInteger
            If Not BigInteger.TryParse(s, v) OrElse v.Sign < 0 OrElse v > ULong.MaxValue Then Return False
            If (fn = "fibonacci" OrElse fn = "fibonacci_into" OrElse fn = "primes_into") AndAlso v > Integer.MaxValue Then Return False
        Next
        Return True
    End Function

    Private Function BeyondU64(want As String) As Boolean
        For Each s As String In want.Split(New Char() {";"c, "["c, "]"c, ","c}, StringSplitOptions.RemoveEmptyEntries)
            Dim v As BigInteger
            If BigInteger.TryParse(s, v) AndAlso v > ULong.MaxValue Then Return True
        Next
        Return False
    End Function

    Private Sub Replay(table As String)
        Dim number As Integer = 0
        For Each line As String In File.ReadLines(table, Encoding.UTF8)
            number += 1
            If line.Length = 0 OrElse line(0) = "#"c Then Continue For
            Dim c As String() = line.Split(vbTab(0))
            If c.Length < 4 OrElse c(0) = "function" Then Continue For
            Dim fn As String = c(0)
            If Not IsKnown(fn) Then Continue For
            If c(1).Contains("[") OrElse Not Fits(fn, c(1)) Then Continue For
            rowsRun += 1
            Dim what As String = "row " & number & " " & fn & "(" & c(1) & ")"
            Dim error1 As String = c(2)
            Try
                Dim got As String = CallFunction(fn, c(1))
                If error1 <> "-" Then
                    Fail(what & ": want error " & error1 & ", got " & got)
                Else
                    Same(c(3), got, what)
                End If
            Catch e As SequencesException
                If error1 = "-" AndAlso e.Kind = ErrorKind.Overflow AndAlso BeyondU64(c(3)) Then
                    Continue For
                End If
                If error1 = "Overflow" Then
                    Same("Overflow", e.Kind.ToString(), what)
                ElseIf error1 = "NoValue" Then
                    Same("NoValue", e.Kind.ToString(), what)
                ElseIf error1.StartsWith("InvalidInput:", StringComparison.Ordinal) Then
                    Same("InvalidInput", e.Kind.ToString(), what)
                    Same(error1.Substring("InvalidInput:".Length), e.Field, what & " field")
                Else
                    Fail(what & ": unexpected " & e.Message)
                End If
            End Try
        Next
    End Sub

    Private Function IsKnown(fn As String) As Boolean
        Select Case fn
            Case "totient", "mobius", "fibonacci", "binomial", "fibonacci_into", "primes_into", "fibonacci_index"
                Return True
            Case Else
                Return False
        End Select
    End Function

    ' The rejected input: the exception has the kind and the field.
    Private Sub Errors()
        Try
            Sequences.Totient(0UL)
            Fail("totient(0) did not throw")
        Catch e As SequencesException
            Same("InvalidInput", e.Kind.ToString(), "totient(0) kind")
            Same("n", e.Field, "totient(0) field")
        End Try
        Try
            Sequences.Factorial(1000UI)
            Fail("factorial(1000) did not throw")
        Catch e As SequencesException
            Same("Overflow", e.Kind.ToString(), "factorial(1000) kind")
        End Try
    End Sub

    ' The form with 128-bit numbers: a transform of an array.
    Private Sub Transform()
        Dim r As Int128() = Sequences.BinomialTransform(New Int128() {1, 1})
        Same("[1,2]", Text(r), "binomial transform of [1,1]")
    End Sub

    ' Each function name of the page exists in the assembly.
    Private Sub PageNames(root As String)
        Dim page As String = File.ReadAllText(Path.Combine(root, "vb", "README.md"))
        Dim methods As New HashSet(Of String)
        For Each m As MethodInfo In GetType(Sequences).GetMethods(BindingFlags.Public Or BindingFlags.Static)
            methods.Add(m.Name)
        Next
        Dim count As Integer = 0
        For Each line As String In page.Split(ControlChars.Lf)
            If line.StartsWith("| `", StringComparison.Ordinal) Then
                Dim name As String = line.Substring(3, line.IndexOf("`"c, 3) - 3)
                count += 1
                If Not methods.Contains(name) Then Fail("the page names " & name & ", the assembly has no such method")
            End If
        Next
        If count < 30 Then Fail("the page table has only " & count & " functions")
    End Sub

    Function Main(args As String()) As Integer
        Dim rootDir As String = Root()
        Errors()
        Transform()
        If Sequences.Version().Length = 0 Then Fail("version is empty")
        PageNames(rootDir)
        Replay(If(args.Length > 0, args(0), Path.Combine(rootDir, "tests", "fixtures", "values.tsv")))
        If rowsRun < 100 Then Fail("only " & rowsRun & " rows replayed")
        If failures > 0 Then
            Console.Error.WriteLine(failures & " failures")
            Return 1
        End If
        Console.WriteLine("vb tests passed (" & rowsRun & " rows)")
        Return 0
    End Function
End Module
