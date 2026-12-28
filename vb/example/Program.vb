Imports System
Imports RiceMath.Sequences

Module Program
    Sub Main()
        Console.WriteLine("Fibonacci(10) = " & Sequences.Fibonacci(10UI))
        Console.WriteLine("Totient(36) = " & Sequences.Totient(36UL))
        Console.WriteLine("Binomial(10, 3) = " & Sequences.Binomial(10UL, 3UL))
        Console.WriteLine("First primes: " & String.Join(" ", Sequences.PrimesInto(5)))
        Try
            Sequences.Totient(0UL)
        Catch ex As SequencesException
            Console.WriteLine("Error kind: " & ex.Kind.ToString())
            Console.WriteLine("Error field: " & ex.Field)
        End Try
    End Sub
End Module
