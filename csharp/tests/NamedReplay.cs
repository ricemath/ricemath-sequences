using System.Numerics;
using System.Text;

namespace RiceMath.Sequences.Tests;

/// <summary>Replays tests/generated/named_numbers.tsv. A value beyond the width of a form must throw Overflow.</summary>
internal static class NamedReplay
{
    private static readonly BigInteger U64 = ulong.MaxValue;
    private static readonly BigInteger U128 = (BigInteger.One << 128) - 1;

    private static void Same(BigInteger want, BigInteger max, Func<BigInteger> call, string what)
    {
        try
        {
            BigInteger got = call();
            Check.IsTrue(want <= max, what + ": value beyond the width did not throw");
            Check.Equal(want, got, what);
        }
        catch (SequencesException e)
        {
            Check.IsTrue(want > max && e.Kind == ErrorKind.Overflow, what + ": unexpected " + e.Message);
        }
    }

    internal static void Run(string table)
    {
        int rows = 0;
        foreach (string line in File.ReadLines(table, Encoding.UTF8))
        {
            if (line.StartsWith('#') || line.StartsWith("function\t") || string.IsNullOrWhiteSpace(line))
            {
                continue;
            }
            string[] c = line.Split('\t');
            if (c[0] == "prime_count" || c[0] == "prime_count_work_len")
            {
                ulong x = ulong.Parse(c[1]);
                rows++;
                if (c[0] == "prime_count")
                {
                    Check.Equal(ulong.Parse(c[2]), Sequences.PrimeCount(x), "prime_count(" + x + ")");
                }
                else
                {
                    Check.Equal(int.Parse(c[2]), Sequences.PrimeCountWorkLen(x), "prime_count_work_len(" + x + ")");
                }
                continue;
            }
            uint n = uint.Parse(c[1]);
            string what = c[0] + "(" + n + ")";
            rows++;
            switch (c[0])
            {
                case "motzkin":
                    Same(BigInteger.Parse(c[2]), U64, () => Sequences.Motzkin(n), what);
                    Same(BigInteger.Parse(c[2]), U128, () => (BigInteger)Sequences.MotzkinU128(n), what + " u128");
                    break;
                case "schroeder_large":
                    Same(BigInteger.Parse(c[2]), U64, () => Sequences.SchroederLarge(n), what);
                    Same(BigInteger.Parse(c[2]), U128, () => (BigInteger)Sequences.SchroederLargeU128(n), what + " u128");
                    break;
                case "schroeder_small":
                    Same(BigInteger.Parse(c[2]), U64, () => Sequences.SchroederSmall(n), what);
                    Same(BigInteger.Parse(c[2]), U128, () => (BigInteger)Sequences.SchroederSmallU128(n), what + " u128");
                    break;
                case "zigzag":
                    Same(BigInteger.Parse(c[2]), U64, () => Sequences.Zigzag(n), what);
                    Same(BigInteger.Parse(c[2]), U128, () => (BigInteger)Sequences.ZigzagU128(n), what + " u128");
                    break;
                case "zigzag_work_len":
                    Check.Equal(int.Parse(c[2]), Sequences.ZigzagWorkLen(n), what);
                    break;
                case "genocchi":
                    {
                        BigInteger want = BigInteger.Parse(c[2]);
                        try
                        {
                            Check.Equal(want, (BigInteger)Sequences.Genocchi(n), what);
                        }
                        catch (SequencesException e)
                        {
                            Check.IsTrue(e.Kind == ErrorKind.Overflow, what + ": unexpected " + e.Message);
                        }
                        break;
                    }
                case "bernoulli":
                    {
                        string[] f = c[2].Split('/');
                        try
                        {
                            var b = Sequences.Bernoulli(n);
                            Check.Equal(f[0], b.Numerator.ToString(), what + " numerator");
                            Check.Equal(f[1], b.Denominator.ToString(), what + " denominator");
                        }
                        catch (SequencesException e)
                        {
                            Check.IsTrue(e.Kind == ErrorKind.Overflow, what + ": unexpected " + e.Message);
                        }
                        break;
                    }
                default:
                    rows--;
                    break;
            }
        }
        Check.IsTrue(rows > 800, "too few named rows: " + rows);
        Console.WriteLine("replayed " + rows + " named-number rows");
    }
}
