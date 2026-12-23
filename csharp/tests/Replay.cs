using System.Numerics;
using System.Text;

namespace RiceMath.Sequences.Tests;

/// <summary>Replays the shared table of exact results. Every result is an exact integer, so there is no tolerance.</summary>
internal static class Replay
{
    private static readonly BigInteger U64 = ulong.MaxValue;
    private static readonly BigInteger U32 = uint.MaxValue;

    internal static int Rows;
    internal static int Skipped;

    private static List<string> Split(string s)
    {
        var r = new List<string>();
        int depth = 0;
        int start = 0;
        for (int i = 0; i < s.Length; i++)
        {
            if (s[i] == '[')
            {
                depth++;
            }
            else if (s[i] == ']')
            {
                depth--;
            }
            else if (s[i] == ';' && depth == 0)
            {
                r.Add(s[start..i]);
                start = i + 1;
            }
        }
        r.Add(s[start..]);
        return r;
    }

    private static string[] Items(string s) =>
        s.Length <= 2 ? [] : s[1..^1].Split(',');

    private static Int128[] L128(string s) => Items(s).Select(Int128.Parse).ToArray();

    private static ulong[] L64(string s) => Items(s).Select(ulong.Parse).ToArray();

    private static string Text<T>(IEnumerable<T> v) => "[" + string.Join(",", v) + "]";

    private static string Run(string fn, List<string> a)
    {
        ulong U(int i) => ulong.Parse(a[i]);
        uint W(int i) => uint.Parse(a[i]);
        int I(int i) => int.Parse(a[i]);
        switch (fn)
        {
            case "totient": return Sequences.Totient(U(0)).ToString();
            case "mobius": return Sequences.Mobius(U(0)).ToString();
            case "divisor_count": return Sequences.DivisorCount(U(0)).ToString();
            case "divisor_sigma": return Sequences.DivisorSigma(W(0), U(1)).ToString();
            case "omega": return Sequences.Omega(U(0)).ToString();
            case "big_omega": return Sequences.BigOmega(U(0)).ToString();
            case "binomial": return Sequences.Binomial(U(0), U(1)).ToString();
            case "catalan": return Sequences.Catalan(W(0)).ToString();
            case "bell": return Sequences.Bell(W(0)).ToString();
            case "stirling2": return Sequences.Stirling2(W(0), W(1)).ToString();
            case "stirling1": return Sequences.Stirling1(W(0), W(1)).ToString();
            case "factorial": return Sequences.Factorial(W(0)).ToString();
            case "double_factorial": return Sequences.DoubleFactorial(W(0)).ToString();
            case "subfactorial": return Sequences.Subfactorial(W(0)).ToString();
            case "polygonal": return Sequences.Polygonal(W(0), U(1)).ToString();
            case "pyramidal": return Sequences.Pyramidal(W(0), U(1)).ToString();
            case "polygonal_index": return Sequences.PolygonalIndex(W(0), U(1))?.ToString() ?? "none";
            case "fibonacci": return Sequences.Fibonacci(W(0)).ToString();
            case "lucas": return Sequences.Lucas(W(0)).ToString();
            case "fibonacci_index": return Sequences.FibonacciIndex(UInt128.Parse(a[0]))?.ToString() ?? "none";
            case "fibonacci_into": return Text(Sequences.FibonacciInto(I(0)));
            case "partitions_into": return Text(Sequences.PartitionsInto(I(0)));
            case "distinct_partitions_into": return Text(Sequences.DistinctPartitionsInto(I(0)));
            case "primes_into": return Text(Sequences.PrimesInto(I(0)));
            case "is_prime": return Sequences.IsPrime(U(0)) ? "true" : "false";
            case "next_prime": return Sequences.NextPrime(U(0)).ToString();
            case "prev_prime": return Sequences.PrevPrime(U(0)).ToString();
            case "nth_prime": return Sequences.NthPrime(W(0)).ToString();
            case "binomial_transform": return Text(Sequences.BinomialTransform(L128(a[0]), I(1)));
            case "inverse_binomial_transform": return Text(Sequences.InverseBinomialTransform(L128(a[0]), I(1)));
            case "mobius_transform": return Text(Sequences.MobiusTransform(L128(a[0]), I(1)));
            case "inverse_mobius_transform": return Text(Sequences.InverseMobiusTransform(L128(a[0]), I(1)));
            case "euler_transform": return Text(Sequences.EulerTransform(L128(a[0]), I(1), I(2)));
            case "inverse_euler_transform": return Text(Sequences.InverseEulerTransform(L128(a[0]), I(1), I(2)));
            case "berlekamp_massey":
                {
                    ulong[] r = Sequences.BerlekampMassey(L64(a[0]), U(1), I(2), I(3));
                    return r.Length + ";" + Text(r);
                }
            case "guess_linear_recurrence":
                {
                    Int128[]? r = Sequences.GuessLinearRecurrence(L128(a[0]), I(1), I(2));
                    return r is null ? "none" : r.Length + ";" + Text(r);
                }
            case "linear_recurrence_nth":
                return Sequences.LinearRecurrenceNth(L128(a[0]), L128(a[1]), U(2), I(3)).ToString();
            case "linear_recurrence_nth_mod":
                return Sequences.LinearRecurrenceNthMod(L64(a[0]), L64(a[1]), U(2), U(3), I(4)).ToString();
            default:
                throw new ArgumentException("unknown function " + fn);
        }
    }

    private static bool InRange(string fn, List<string> a)
    {
        for (int i = 0; i < a.Count; i++)
        {
            string s = a[i];
            if (s.StartsWith('[') || fn == "fibonacci_index")
            {
                continue;
            }
            bool u32 = fn switch
            {
                "divisor_sigma" or "polygonal" or "pyramidal" or "polygonal_index" => i == 0,
                "catalan" or "bell" or "stirling1" or "stirling2" or "factorial" or "double_factorial"
                    or "subfactorial" or "fibonacci" or "lucas" or "nth_prime" => true,
                _ => false,
            };
            bool buffer = fn.EndsWith("_into") || fn.EndsWith("transform")
                || (fn == "berlekamp_massey" && i >= 2)
                || (fn == "guess_linear_recurrence" && i >= 1)
                || (fn.StartsWith("linear_recurrence_nth") && i == a.Count - 1);
            BigInteger max = buffer ? int.MaxValue : u32 ? U32 : U64;
            if (!BigInteger.TryParse(s, out BigInteger v) || v.Sign < 0 || v > max)
            {
                return false;
            }
        }
        return true;
    }

    private static bool BeyondU64(string fn, string want)
    {
        if (fn.EndsWith("transform") || fn == "guess_linear_recurrence" || fn == "linear_recurrence_nth")
        {
            return false;
        }
        foreach (string number in want.Split(new[] { ';', '[', ']', ',' }, StringSplitOptions.RemoveEmptyEntries))
        {
            if (BigInteger.TryParse(number, out BigInteger v) && v > U64)
            {
                return true;
            }
        }
        return false;
    }

    private static void Row(string line, int number)
    {
        string[] c = line.Split('\t');
        string fn = c[0];
        List<string> args = Split(c[1]);
        string error = c[2];
        string want = c[3];
        if (!InRange(fn, args))
        {
            Skipped++;
            return;
        }
        Rows++;
        string what = "row " + number + " " + fn + "(" + c[1] + ")";
        string got;
        try
        {
            got = Run(fn, args);
        }
        catch (SequencesException e)
        {
            if (error == "-" && e.Kind == ErrorKind.Overflow && BeyondU64(fn, want))
            {
                return;
            }
            if (error == "Overflow")
            {
                Check.Equal(ErrorKind.Overflow, e.Kind, what);
            }
            else if (error == "NoValue")
            {
                Check.Equal(ErrorKind.NoValue, e.Kind, what);
            }
            else if (error.StartsWith("InvalidInput:"))
            {
                Check.Equal(ErrorKind.InvalidInput, e.Kind, what);
                Check.Equal(error["InvalidInput:".Length..], e.Field, what + " field");
            }
            else
            {
                Check.Fail(what + ": unexpected " + e.Message);
            }
            return;
        }
        if (error != "-")
        {
            Check.Fail(what + ": want error " + error + ", got " + got);
            return;
        }
        Check.Equal(want, got, what);
    }

    internal static void Run(string table)
    {
        int n = 0;
        foreach (string line in File.ReadLines(table, Encoding.UTF8))
        {
            n++;
            if (line.StartsWith('#') || line.StartsWith("function\t") || string.IsNullOrWhiteSpace(line))
            {
                continue;
            }
            Row(line, n);
        }
        Check.IsTrue(Rows > 1500, "too few replayed rows: " + Rows);
        Console.WriteLine("replayed " + Rows + " rows, " + Skipped + " beyond the C argument types");
    }
}
