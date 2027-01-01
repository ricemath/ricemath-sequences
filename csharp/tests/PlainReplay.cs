using System.Numerics;
using System.Text;
using System.Text.RegularExpressions;

namespace RiceMath.Sequences.Tests;

/// <summary>Replays the rows of tests/data/plain_api.tsv for radical, abc_quality, is_prime_u128, factor and factor_u128.</summary>
internal static partial class PlainReplay
{
    [GeneratedRegex(@"^radical\(([0-9_]+)( \* ([0-9_]+))?\)\tOk\((\d+)\)$")]
    private static partial Regex RadicalRow();

    [GeneratedRegex(@"^abc_quality\(([0-9_]+), ([0-9_]+)( \* ([0-9_]+))?, ([0-9_]+)(_u64\.pow\((\d+)\))?\)\tOk\(([0-9.]+)\)$")]
    private static partial Regex AbcRow();

    [GeneratedRegex(@"^factor_from\(([0-9_]+)\)\t\(Ok\((\d+)\), \[(.*)\]\)$")]
    private static partial Regex FactorRow();

    [GeneratedRegex(@"\((\d+), (\d+)\)")]
    private static partial Regex Pair();

    private static BigInteger Num(string s) => BigInteger.Parse(s.Replace("_", string.Empty));

    internal static void Run(string table)
    {
        int rows = 0;
        foreach (string line in File.ReadLines(table, Encoding.UTF8))
        {
            Match m = RadicalRow().Match(line);
            if (m.Success)
            {
                BigInteger n = Num(m.Groups[1].Value) * (m.Groups[3].Success ? Num(m.Groups[3].Value) : 1);
                Check.Equal(ulong.Parse(m.Groups[4].Value), Sequences.Radical((ulong)n), "radical(" + n + ")");
                rows++;
                continue;
            }
            m = AbcRow().Match(line);
            if (m.Success)
            {
                BigInteger b = Num(m.Groups[2].Value) * (m.Groups[4].Success ? Num(m.Groups[4].Value) : 1);
                BigInteger c = m.Groups[7].Success
                    ? BigInteger.Pow(Num(m.Groups[5].Value), int.Parse(m.Groups[7].Value))
                    : Num(m.Groups[5].Value);
                double got = Sequences.AbcQuality((ulong)Num(m.Groups[1].Value), (ulong)b, (ulong)c);
                double want = double.Parse(m.Groups[8].Value, System.Globalization.CultureInfo.InvariantCulture);
                Check.IsTrue(Math.Abs(got - want) < 1e-12, "abc_quality: want " + want + ", got " + got);
                rows++;
                continue;
            }
            m = FactorRow().Match(line);
            if (m.Success)
            {
                int count = int.Parse(m.Groups[2].Value);
                var want = Pair().Matches(m.Groups[3].Value).Take(count)
                    .Select(x => (ulong.Parse(x.Groups[1].Value), uint.Parse(x.Groups[2].Value))).ToArray();
                var got = Sequences.Factor((ulong)Num(m.Groups[1].Value));
                Check.IsTrue(want.SequenceEqual(got), "factor(" + m.Groups[1].Value + ")");
                rows++;
            }
        }
        Check.IsTrue(rows >= 6, "too few plain rows: " + rows);
        Own();
        Console.WriteLine("replayed " + rows + " plain-api rows");
    }

    /// <summary>Cross-checks between the forms: no value is typed here except the bounds of the types.</summary>
    private static void Own()
    {
        UInt128 mersenne = (UInt128.One << 127) - 1;
        Check.Equal(PrimeClass.ProbablePrime, Sequences.IsPrimeU128(mersenne), "2^127-1 is probably prime");
        Check.Equal(PrimeClass.Composite, Sequences.IsPrimeU128(mersenne - 1), "2^127-2 is composite");
        for (ulong n = 2; n < 300; n++)
        {
            bool p = Sequences.IsPrime(n);
            Check.Equal(p ? PrimeClass.Prime : PrimeClass.Composite, Sequences.IsPrimeU128(n), "is_prime_u128(" + n + ")");
            var f = Sequences.Factor(n);
            BigInteger prod = 1;
            BigInteger rad = 1;
            foreach (var (pr, e) in f)
            {
                prod *= BigInteger.Pow(pr, (int)e);
                rad *= pr;
            }
            Check.Equal((BigInteger)n, prod, "factor product " + n);
            Check.Equal((ulong)rad, Sequences.Radical(n), "radical(" + n + ")");
            var (f2, rest) = Sequences.FactorU128(n, 1000);
            Check.IsTrue(rest == UInt128.One && f2.Length == f.Length, "factor_u128(" + n + ")");
        }
        Check.Equal(SequencesExceptionKind(() => Sequences.Factor(0)), ErrorKind.InvalidInput, "factor(0)");
        Check.Equal(SequencesExceptionKind(() => Sequences.Radical(0)), ErrorKind.InvalidInput, "radical(0)");
    }

    private static ErrorKind? SequencesExceptionKind(Action a)
    {
        try
        {
            a();
        }
        catch (SequencesException e)
        {
            return e.Kind;
        }
        return null;
    }
}
