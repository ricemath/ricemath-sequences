using System.Reflection;
using System.Text.RegularExpressions;

namespace RiceMath.Sequences.Tests;

/// <summary>A tiny check helper: a failure is counted and printed; the exit code tells the result.</summary>
internal static class Check
{
    internal static int Failures;

    internal static void Fail(string message)
    {
        Failures++;
        if (Failures <= 20)
        {
            Console.Error.WriteLine("FAIL: " + message);
        }
    }

    internal static void IsTrue(bool condition, string what)
    {
        if (!condition)
        {
            Fail(what);
        }
    }

    internal static void Equal<T>(T want, T got, string what)
    {
        if (!EqualityComparer<T>.Default.Equals(want, got))
        {
            Fail(what + ": want " + want + ", got " + got);
        }
    }
}

internal static class Program
{
    /// <summary>Functions of the header with no method of their own, each with the reason named in csharp/README.md.</summary>
    private static readonly string[] Exceptions =
    [
        "error_kind",
        "prime_count",
        "prime_count_work_len",
        "is_prime_u128",
        "factor",
        "factor_u128",
        "radical",
        "abc_quality",
    ];

    private static string Root()
    {
        string? dir = AppContext.BaseDirectory;
        while (dir is not null && !File.Exists(Path.Combine(dir, "capi", "include", "ricemath_sequences.h")))
        {
            dir = Path.GetDirectoryName(dir);
        }
        return dir ?? throw new InvalidOperationException("repository root not found");
    }

    private static string Pascal(string snake) =>
        string.Concat(snake.Split('_').Select(p => char.ToUpperInvariant(p[0]) + p[1..]));

    private static void Coverage(string root)
    {
        string header = File.ReadAllText(Path.Combine(root, "capi", "include", "ricemath_sequences.h"));
        string readme = File.ReadAllText(Path.Combine(root, "csharp", "README.md"));
        var names = Regex.Matches(header, @"^[^#/ ][^(\n]* \*? ?rm_sequences_([a-z0-9_]+)\(", RegexOptions.Multiline)
            .Select(m => m.Groups[1].Value).ToList();
        Check.IsTrue(names.Count >= 40, "header functions found: " + names.Count);
        var methods = typeof(Sequences).GetMethods(BindingFlags.Public | BindingFlags.Static)
            .Select(m => m.Name).ToHashSet();
        foreach (string name in names)
        {
            if (Exceptions.Contains(name))
            {
                Check.IsTrue(readme.Contains("rm_sequences_" + name), "README names exception " + name);
            }
            else
            {
                Check.IsTrue(methods.Contains(Pascal(name)), "no C# method for " + name);
            }
        }
    }

    private static void Errors()
    {
        SequencesException e = Assert(() => Sequences.Totient(0));
        Check.Equal(ErrorKind.InvalidInput, e.Kind, "totient(0) kind");
        Check.Equal("n", e.Field, "totient(0) field");
        Check.Equal(1, e.Position, "totient(0) position");
        e = Assert(() => Sequences.Factorial(1000));
        Check.Equal(ErrorKind.Overflow, e.Kind, "factorial(1000) kind");
        Check.IsTrue(Sequences.IsPrime(97), "97 is prime");
        e = Assert(() => Sequences.ZigzagU128(1000));
        Check.Equal(ErrorKind.Overflow, e.Kind, "zigzag(1000) kind");
        e = Assert(() => Sequences.Bernoulli(1000));
        Check.IsTrue(e.Kind == ErrorKind.Overflow || e.Kind == ErrorKind.InvalidInput, "bernoulli(1000) kind");
        e = Assert(() => Sequences.MotzkinU128(100000));
        Check.Equal(ErrorKind.Overflow, e.Kind, "motzkin(100000) kind");
    }

    private static SequencesException Assert(Action a)
    {
        try
        {
            a();
        }
        catch (SequencesException e)
        {
            return e;
        }
        Check.Fail("no exception");
        throw new InvalidOperationException("no exception");
    }

    private static void Threads()
    {
        var failed = new int[4];
        var threads = Enumerable.Range(0, 4).Select(t => new Thread(() =>
        {
            for (int i = 0; i < 2000; i++)
            {
                ulong n = (ulong)(i + 2);
                if (Sequences.IsPrime(n) != (Sequences.PrevPrime(n + 1) == n))
                {
                    failed[t]++;
                }
                if (Sequences.Fibonacci(20) != 6765UL || Sequences.PrimesInto(5)[4] != 11UL)
                {
                    failed[t]++;
                }
            }
        })).ToList();
        threads.ForEach(t => t.Start());
        threads.ForEach(t => t.Join());
        Check.Equal(0, failed.Sum(), "thread failures");
    }

    private static int Main(string[] args)
    {
        string root = Root();
        Coverage(root);
        Errors();
        Threads();
        Check.Equal(sizeof(char), 2, "sanity");
        Check.IsTrue(Sequences.Version().Length > 0, "version");
        NamedReplay.Run(Path.Combine(root, "tests", "generated", "named_numbers.tsv"));
        Replay.Run(args.Length > 0 ? args[0] : Path.Combine(root, "tests", "fixtures", "values.tsv"));
        if (Check.Failures > 0)
        {
            Console.Error.WriteLine(Check.Failures + " failures");
            return 1;
        }
        Console.WriteLine("csharp tests passed");
        return 0;
    }
}
