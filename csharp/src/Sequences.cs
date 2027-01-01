using System.Runtime.InteropServices;

namespace RiceMath.Sequences;

/// <summary>A zeroed, 16-byte aligned native buffer.</summary>
internal sealed unsafe class Buf<T> : IDisposable
    where T : unmanaged
{
    private readonly void* ptr;

    internal Buf(int length, ReadOnlySpan<T> init = default)
    {
        ArgumentOutOfRangeException.ThrowIfNegative(length);
        Length = length;
        nuint bytes = (nuint)Math.Max(1, length) * (nuint)sizeof(T);
        ptr = NativeMemory.AlignedAlloc(bytes, 16);
        NativeMemory.Clear(ptr, bytes);
        init.CopyTo(new Span<T>(ptr, length));
    }

    internal int Length { get; }

    internal T* P => (T*)ptr;

    internal T[] ToArray(int count) => new Span<T>(ptr, count).ToArray();

    public void Dispose() => NativeMemory.AlignedFree(ptr);
}

/// <summary>Exact integer sequence functions. Every result is exact; a result that does not fit throws.</summary>
public static unsafe class Sequences
{
    private static void Check(int code, Detail* d)
    {
        if (code != 0)
        {
            throw new SequencesException(code, d);
        }
    }

    private static ulong U64(delegate*<ulong, ulong*, Detail*, int> f, ulong n)
    {
        Detail d = default;
        ulong o;
        Check(f(n, &o, &d), &d);
        return o;
    }

    private static ulong U64(delegate*<uint, ulong*, Detail*, int> f, uint n)
    {
        Detail d = default;
        ulong o;
        Check(f(n, &o, &d), &d);
        return o;
    }

    private static ulong U64(delegate*<uint, ulong, ulong*, Detail*, int> f, uint a, ulong n)
    {
        Detail d = default;
        ulong o;
        Check(f(a, n, &o, &d), &d);
        return o;
    }

    private static ulong U64(delegate*<ulong, ulong, ulong*, Detail*, int> f, ulong a, ulong b)
    {
        Detail d = default;
        ulong o;
        Check(f(a, b, &o, &d), &d);
        return o;
    }

    private static ulong U64(delegate*<uint, uint, ulong*, Detail*, int> f, uint a, uint b)
    {
        Detail d = default;
        ulong o;
        Check(f(a, b, &o, &d), &d);
        return o;
    }

    private static ulong[] Prefix(delegate*<ulong*, nuint, Detail*, int> f, int count)
    {
        using var o = new Buf<ulong>(count);
        Detail d = default;
        Check(f(o.P, (nuint)count, &d), &d);
        return o.ToArray(count);
    }

    private static Int128[] Transform(delegate*<Int128*, nuint, Int128*, nuint, Detail*, int> f, ReadOnlySpan<Int128> a, int outLen)
    {
        using var i = new Buf<Int128>(a.Length, a);
        using var o = new Buf<Int128>(outLen);
        Detail d = default;
        Check(f(i.P, (nuint)a.Length, o.P, (nuint)outLen, &d), &d);
        return o.ToArray(Math.Min(outLen, a.Length));
    }

    private static Int128[] Euler(delegate*<Int128*, nuint, Int128*, nuint, Int128*, nuint, Detail*, int> f, ReadOnlySpan<Int128> a, int outLen, int workLen)
    {
        using var i = new Buf<Int128>(a.Length, a);
        using var o = new Buf<Int128>(outLen);
        using var w = new Buf<Int128>(workLen);
        Detail d = default;
        Check(f(i.P, (nuint)a.Length, o.P, (nuint)outLen, w.P, (nuint)workLen, &d), &d);
        return o.ToArray(Math.Min(outLen, a.Length));
    }

    /// <summary>The Motzkin number M(n) in 64 bits.</summary>
    public static ulong Motzkin(uint n) => U64(&Native.Motzkin, n);

    /// <summary>The Motzkin number M(n) in 128 bits.</summary>
    public static UInt128 MotzkinU128(uint n) => U128(&Native.MotzkinU128, n);

    /// <summary>The large Schroeder number of index n in 64 bits.</summary>
    public static ulong SchroederLarge(uint n) => U64(&Native.SchroederLarge, n);

    /// <summary>The large Schroeder number of index n in 128 bits.</summary>
    public static UInt128 SchroederLargeU128(uint n) => U128(&Native.SchroederLargeU128, n);

    /// <summary>The small Schroeder number of index n in 64 bits.</summary>
    public static ulong SchroederSmall(uint n) => U64(&Native.SchroederSmall, n);

    /// <summary>The small Schroeder number of index n in 128 bits.</summary>
    public static UInt128 SchroederSmallU128(uint n) => U128(&Native.SchroederSmallU128, n);

    /// <summary>The number of work entries that Zigzag needs for n.</summary>
    public static int ZigzagWorkLen(uint n)
    {
        Detail d = default;
        nuint o;
        Check(Native.ZigzagWorkLen(n, &o, &d), &d);
        return checked((int)o);
    }

    /// <summary>The zigzag (up/down) number of n in 64 bits.</summary>
    public static ulong Zigzag(uint n)
    {
        using var w = new Buf<UInt128>(ZigzagWorkLen(n));
        Detail d = default;
        ulong o;
        Check(Native.Zigzag(n, w.P, (nuint)w.Length, &o, &d), &d);
        return o;
    }

    /// <summary>The zigzag (up/down) number of n in 128 bits.</summary>
    public static UInt128 ZigzagU128(uint n)
    {
        using var w = new Buf<UInt128>(ZigzagWorkLen(n));
        Detail d = default;
        using var o = new Buf<UInt128>(1);
        Check(Native.ZigzagU128(n, w.P, (nuint)w.Length, o.P, &d), &d);
        return o.ToArray(1)[0];
    }

    /// <summary>The Bernoulli number B(n) as a numerator and a denominator.</summary>
    public static (Int128 Numerator, UInt128 Denominator) Bernoulli(uint n)
    {
        using var w = new Buf<UInt128>(ZigzagWorkLen(n));
        Detail d = default;
        using var num = new Buf<Int128>(1);
        using var den = new Buf<UInt128>(1);
        Check(Native.Bernoulli(n, w.P, (nuint)w.Length, num.P, den.P, &d), &d);
        return (num.ToArray(1)[0], den.ToArray(1)[0]);
    }

    /// <summary>The Genocchi number G(n).</summary>
    public static Int128 Genocchi(uint n)
    {
        using var w = new Buf<UInt128>(ZigzagWorkLen(n));
        Detail d = default;
        using var o = new Buf<Int128>(1);
        Check(Native.Genocchi(n, w.P, (nuint)w.Length, o.P, &d), &d);
        return o.ToArray(1)[0];
    }

    private static UInt128 U128(delegate*<uint, UInt128*, Detail*, int> f, uint n)
    {
        Detail d = default;
        using var o = new Buf<UInt128>(1);
        Check(f(n, o.P, &d), &d);
        return o.ToArray(1)[0];
    }

    /// <summary>The Euler totient of n (n at least 1).</summary>
    public static ulong Totient(ulong n) => U64(&Native.Totient, n);

    /// <summary>The Moebius sign of n: -1, 0 or 1 (n at least 1).</summary>
    public static int Mobius(ulong n)
    {
        Detail d = default;
        sbyte o;
        Check(Native.Mobius(n, &o, &d), &d);
        return o;
    }

    /// <summary>The number of positive divisors of n.</summary>
    public static ulong DivisorCount(ulong n) => U64(&Native.DivisorCount, n);

    /// <summary>The sum of the k-th powers of the positive divisors of n.</summary>
    public static ulong DivisorSigma(uint k, ulong n) => U64(&Native.DivisorSigma, k, n);

    /// <summary>The number of distinct prime factors of n.</summary>
    public static uint Omega(ulong n)
    {
        Detail d = default;
        uint o;
        Check(Native.Omega(n, &o, &d), &d);
        return o;
    }

    /// <summary>The number of prime factors of n, with multiplicity.</summary>
    public static uint BigOmega(ulong n)
    {
        Detail d = default;
        uint o;
        Check(Native.BigOmega(n, &o, &d), &d);
        return o;
    }

    /// <summary>The binomial coefficient n over k.</summary>
    public static ulong Binomial(ulong n, ulong k) => U64(&Native.Binomial, n, k);

    /// <summary>The n-th Catalan number.</summary>
    public static ulong Catalan(uint n) => U64(&Native.Catalan, n);

    /// <summary>The n-th Bell number.</summary>
    public static ulong Bell(uint n) => U64(&Native.Bell, n);

    /// <summary>The Stirling number of the second kind.</summary>
    public static ulong Stirling2(uint n, uint k) => U64(&Native.Stirling2, n, k);

    /// <summary>The unsigned Stirling number of the first kind.</summary>
    public static ulong Stirling1(uint n, uint k) => U64(&Native.Stirling1, n, k);

    /// <summary>The shortest recurrence of seq over the field of the prime p, with default buffers.</summary>
    public static ulong[] BerlekampMassey(ReadOnlySpan<ulong> seq, ulong p) =>
        BerlekampMassey(seq, p, seq.Length + 1, 2 * seq.Length + 2);

    /// <summary>The shortest recurrence of seq modulo p, with buffers of the given sizes.</summary>
    public static ulong[] BerlekampMassey(ReadOnlySpan<ulong> seq, ulong p, int outLen, int workLen)
    {
        using var i = new Buf<ulong>(seq.Length, seq);
        using var o = new Buf<ulong>(outLen);
        using var w = new Buf<ulong>(workLen);
        nuint written;
        Detail d = default;
        Check(Native.BerlekampMassey(i.P, (nuint)seq.Length, p, o.P, (nuint)outLen, w.P, (nuint)workLen, &written, &d), &d);
        return o.ToArray((int)written);
    }

    /// <summary>The factorial of n.</summary>
    public static ulong Factorial(uint n) => U64(&Native.Factorial, n);

    /// <summary>The double factorial of n.</summary>
    public static ulong DoubleFactorial(uint n) => U64(&Native.DoubleFactorial, n);

    /// <summary>The subfactorial of n.</summary>
    public static ulong Subfactorial(uint n) => U64(&Native.Subfactorial, n);

    /// <summary>The n-th s-gonal number.</summary>
    public static ulong Polygonal(uint s, ulong n) => U64(&Native.Polygonal, s, n);

    /// <summary>The n-th s-gonal pyramidal number.</summary>
    public static ulong Pyramidal(uint s, ulong n) => U64(&Native.Pyramidal, s, n);

    /// <summary>The index of x among the s-gonal numbers, or null when x is not one.</summary>
    public static ulong? PolygonalIndex(uint s, ulong x)
    {
        Detail d = default;
        ulong o;
        int found;
        Check(Native.PolygonalIndex(s, x, &o, &found, &d), &d);
        return found != 0 ? o : null;
    }

    /// <summary>The Euler transform of a, with the same length as a.</summary>
    public static Int128[] EulerTransform(ReadOnlySpan<Int128> a) => Euler(&Native.EulerTransform, a, a.Length, a.Length);

    /// <summary>The Euler transform of a, with buffers of the given sizes.</summary>
    public static Int128[] EulerTransform(ReadOnlySpan<Int128> a, int outLen, int workLen) => Euler(&Native.EulerTransform, a, outLen, workLen);

    /// <summary>The inverse Euler transform of b, with the same length as b.</summary>
    public static Int128[] InverseEulerTransform(ReadOnlySpan<Int128> b) => Euler(&Native.InverseEulerTransform, b, b.Length, b.Length);

    /// <summary>The inverse Euler transform of b, with buffers of the given sizes.</summary>
    public static Int128[] InverseEulerTransform(ReadOnlySpan<Int128> b, int outLen, int workLen) => Euler(&Native.InverseEulerTransform, b, outLen, workLen);

    /// <summary>The n-th Fibonacci number.</summary>
    public static ulong Fibonacci(uint n) => U64(&Native.Fibonacci, n);

    /// <summary>The n-th Lucas number.</summary>
    public static ulong Lucas(uint n) => U64(&Native.Lucas, n);

    /// <summary>The first count Fibonacci numbers.</summary>
    public static ulong[] FibonacciInto(int count) => Prefix(&Native.FibonacciInto, count);

    /// <summary>The index of x among the Fibonacci numbers, or null when x is not one.</summary>
    public static uint? FibonacciIndex(UInt128 x)
    {
        if (OperatingSystem.IsWindows())
        {
            throw new PlatformNotSupportedException("FibonacciIndex passes a 128-bit integer by value; the Windows calling convention is not supported");
        }
        Detail d = default;
        uint o;
        int found;
        // The System V and Arm64 conventions pass a 128-bit integer in two 64-bit registers, low half first.
        Check(Native.FibonacciIndex((ulong)x, (ulong)(x >> 64), &o, &found, &d), &d);
        return found != 0 ? o : null;
    }

    /// <summary>The shortest integer linear recurrence of seq, or null when there is none.</summary>
    public static Int128[]? GuessLinearRecurrence(ReadOnlySpan<Int128> seq) =>
        GuessLinearRecurrence(seq, seq.Length + 1, 5 * seq.Length + 2);

    /// <summary>The shortest integer linear recurrence of seq, with buffers of the given sizes.</summary>
    public static Int128[]? GuessLinearRecurrence(ReadOnlySpan<Int128> seq, int outLen, int workLen)
    {
        using var i = new Buf<Int128>(seq.Length, seq);
        using var o = new Buf<Int128>(outLen);
        using var w = new Buf<ulong>(workLen);
        nuint written;
        int found;
        Detail d = default;
        Check(Native.GuessLinearRecurrence(i.P, (nuint)seq.Length, o.P, (nuint)outLen, w.P, (nuint)workLen, &written, &found, &d), &d);
        return found != 0 ? o.ToArray((int)written) : null;
    }

    /// <summary>Term n of the recurrence with the given coefficients and start values.</summary>
    public static Int128 LinearRecurrenceNth(ReadOnlySpan<Int128> coeffs, ReadOnlySpan<Int128> init, ulong n) =>
        LinearRecurrenceNth(coeffs, init, n, 2 * coeffs.Length + 2);

    /// <summary>The same, with a scratch buffer of workLen values.</summary>
    public static Int128 LinearRecurrenceNth(ReadOnlySpan<Int128> coeffs, ReadOnlySpan<Int128> init, ulong n, int workLen)
    {
        using var c = new Buf<Int128>(coeffs.Length, coeffs);
        using var s = new Buf<Int128>(init.Length, init);
        using var w = new Buf<Int128>(workLen);
        using var o = new Buf<Int128>(1);
        Detail d = default;
        Check(Native.LinearRecurrenceNth(c.P, (nuint)coeffs.Length, s.P, (nuint)init.Length, n, w.P, (nuint)w.Length, o.P, &d), &d);
        return *o.P;
    }

    /// <summary>Term n of the recurrence modulo p.</summary>
    public static ulong LinearRecurrenceNthMod(ReadOnlySpan<ulong> coeffs, ReadOnlySpan<ulong> init, ulong n, ulong p) =>
        LinearRecurrenceNthMod(coeffs, init, n, p, 4 * coeffs.Length + 2);

    /// <summary>The same, with a scratch buffer of workLen values.</summary>
    public static ulong LinearRecurrenceNthMod(ReadOnlySpan<ulong> coeffs, ReadOnlySpan<ulong> init, ulong n, ulong p, int workLen)
    {
        using var c = new Buf<ulong>(coeffs.Length, coeffs);
        using var s = new Buf<ulong>(init.Length, init);
        using var w = new Buf<ulong>(workLen);
        using var o = new Buf<ulong>(1);
        Detail d = default;
        Check(Native.LinearRecurrenceNthMod(c.P, (nuint)coeffs.Length, s.P, (nuint)init.Length, n, p, w.P, (nuint)w.Length, o.P, &d), &d);
        return *o.P;
    }

    /// <summary>The first count partition numbers.</summary>
    public static ulong[] PartitionsInto(int count) => Prefix(&Native.PartitionsInto, count);

    /// <summary>The first count numbers of partitions into distinct parts.</summary>
    public static ulong[] DistinctPartitionsInto(int count) => Prefix(&Native.DistinctPartitionsInto, count);

    /// <summary>The first count primes.</summary>
    public static ulong[] PrimesInto(int count) => Prefix(&Native.PrimesInto, count);

    /// <summary>True when n is prime.</summary>
    public static bool IsPrime(ulong n)
    {
        Detail d = default;
        int o;
        Check(Native.IsPrime(n, &o, &d), &d);
        return o != 0;
    }

    /// <summary>The number of ulong work entries that PrimeCount needs for x.</summary>
    public static int PrimeCountWorkLen(ulong x)
    {
        Detail d = default;
        nuint o;
        Check(Native.PrimeCountWorkLen(x, &o, &d), &d);
        return checked((int)o);
    }

    /// <summary>The number of primes at most x. The method makes the work buffer.</summary>
    public static ulong PrimeCount(ulong x)
    {
        using var w = new Buf<ulong>(x < 2 ? 0 : PrimeCountWorkLen(x));
        Detail d = default;
        ulong o;
        Check(Native.PrimeCount(x, w.P, (nuint)w.Length, &o, &d), &d);
        return o;
    }

    /// <summary>The prime test of a 128-bit number: Composite and Prime are exact; ProbablePrime is Baillie-PSW with no proof.</summary>
    public static PrimeClass IsPrimeU128(UInt128 n)
    {
        Detail d = default;
        int o;
        Check(Native.IsPrimeU128(n, &o, &d), &d);
        return (PrimeClass)o;
    }

    /// <summary>The prime factors of n (at least 1) in ascending order, each with its exponent.</summary>
    public static (ulong Prime, uint Exponent)[] Factor(ulong n)
    {
        using var p = new Buf<ulong>(15);
        using var e = new Buf<uint>(15);
        Detail d = default;
        nuint w;
        Check(Native.Factor(n, p.P, e.P, 15, &w, &d), &d);
        var r = new (ulong, uint)[(int)w];
        for (int i = 0; i < r.Length; i++)
        {
            r[i] = (p.P[i], e.P[i]);
        }
        return r;
    }

    /// <summary>The prime factors of a 128-bit n (at least 1) found within maxSteps rho steps. Unsplit is the part not split (1 when complete).</summary>
    public static ((UInt128 Prime, uint Exponent)[] Factors, UInt128 Unsplit) FactorU128(UInt128 n, ulong maxSteps)
    {
        using var p = new Buf<UInt128>(40);
        using var e = new Buf<uint>(40);
        using var rest = new Buf<UInt128>(1);
        Detail d = default;
        nuint w;
        Check(Native.FactorU128(n, maxSteps, p.P, e.P, 40, &w, rest.P, &d), &d);
        var r = new (UInt128, uint)[(int)w];
        for (int i = 0; i < r.Length; i++)
        {
            r[i] = (p.P[i], e.P[i]);
        }
        return (r, *rest.P);
    }

    /// <summary>The radical of n (at least 1): the product of its distinct primes.</summary>
    public static ulong Radical(ulong n) => U64(&Native.Radical, n);

    /// <summary>The quality of the abc triple: ln(c) / ln(radical(a b c)).</summary>
    public static double AbcQuality(ulong a, ulong b, ulong c)
    {
        Detail d = default;
        double o;
        Check(Native.AbcQuality(a, b, c, &o, &d), &d);
        return o;
    }

    /// <summary>The smallest prime above n.</summary>
    public static ulong NextPrime(ulong n) => U64(&Native.NextPrime, n);

    /// <summary>The largest prime below n.</summary>
    public static ulong PrevPrime(ulong n) => U64(&Native.PrevPrime, n);

    /// <summary>The prime at the one-based index n.</summary>
    public static ulong NthPrime(uint n) => U64(&Native.NthPrime, n);

    /// <summary>The binomial transform of a.</summary>
    public static Int128[] BinomialTransform(ReadOnlySpan<Int128> a) => BinomialTransform(a, a.Length);

    /// <summary>The same, with an output buffer of outLen values.</summary>
    public static Int128[] BinomialTransform(ReadOnlySpan<Int128> a, int outLen) => Transform(&Native.BinomialTransform, a, outLen);

    /// <summary>The inverse binomial transform of a.</summary>
    public static Int128[] InverseBinomialTransform(ReadOnlySpan<Int128> a) => InverseBinomialTransform(a, a.Length);

    /// <summary>The same, with an output buffer of outLen values.</summary>
    public static Int128[] InverseBinomialTransform(ReadOnlySpan<Int128> a, int outLen) => Transform(&Native.InverseBinomialTransform, a, outLen);

    /// <summary>The Moebius transform of a.</summary>
    public static Int128[] MobiusTransform(ReadOnlySpan<Int128> a) => MobiusTransform(a, a.Length);

    /// <summary>The same, with an output buffer of outLen values.</summary>
    public static Int128[] MobiusTransform(ReadOnlySpan<Int128> a, int outLen) => Transform(&Native.MobiusTransform, a, outLen);

    /// <summary>The inverse Moebius transform of a.</summary>
    public static Int128[] InverseMobiusTransform(ReadOnlySpan<Int128> a) => InverseMobiusTransform(a, a.Length);

    /// <summary>The same, with an output buffer of outLen values.</summary>
    public static Int128[] InverseMobiusTransform(ReadOnlySpan<Int128> a, int outLen) => Transform(&Native.InverseMobiusTransform, a, outLen);

    /// <summary>The name of an error kind.</summary>
    public static string ErrorKindName(ErrorKind kind) =>
        Marshal.PtrToStringUTF8(Native.ErrorKindName((int)kind)) ?? string.Empty;

    /// <summary>The version of the core crate inside the C library.</summary>
    public static string Version() => Marshal.PtrToStringUTF8(Native.Version()) ?? string.Empty;
}
