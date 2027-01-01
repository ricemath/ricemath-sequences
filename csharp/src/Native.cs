using System.Reflection;
using System.Runtime.InteropServices;

namespace RiceMath.Sequences;

/// <summary>The C struct RmSequencesErrorDetail.</summary>
[StructLayout(LayoutKind.Sequential)]
internal unsafe struct Detail
{
    public int Code;
    public uint Set;
    public ulong Expected;
    public ulong Found;
    public ulong Index;
    public double ExpectedValue;
    public double FoundValue;
    public fixed byte Field[32];
    public fixed byte Reason[128];
}

/// <summary>Source-generated P/Invoke declarations of capi/include/ricemath_sequences.h.</summary>
internal static unsafe partial class Native
{
    internal const string Lib = "ricemath_sequences_capi";
    internal const string EnvVar = "RICEMATH_SEQUENCES_LIB";

    static Native()
    {
        NativeLibrary.SetDllImportResolver(typeof(Native).Assembly, Resolve);
    }

    /// <summary>The file name of the C library on this platform.</summary>
    internal static string FileName =>
        RuntimeInformation.IsOSPlatform(OSPlatform.Windows) ? "ricemath_sequences_capi.dll"
        : RuntimeInformation.IsOSPlatform(OSPlatform.OSX) ? "libricemath_sequences_capi.dylib"
        : "libricemath_sequences_capi.so";

    /// <summary>The portable runtime id of the package folder, such as linux-x64 or win-arm64.</summary>
    internal static string PortableRid
    {
        get
        {
            string os = RuntimeInformation.IsOSPlatform(OSPlatform.Windows) ? "win"
                : RuntimeInformation.IsOSPlatform(OSPlatform.OSX) ? "osx"
                : "linux";
            string arch = RuntimeInformation.ProcessArchitecture == Architecture.Arm64 ? "arm64" : "x64";
            return os + "-" + arch;
        }
    }

    private static IntPtr Resolve(string name, Assembly assembly, DllImportSearchPath? path)
    {
        if (name != Lib)
        {
            return IntPtr.Zero;
        }
        IntPtr h;
        string? env = Environment.GetEnvironmentVariable(EnvVar);
        if (!string.IsNullOrEmpty(env) && NativeLibrary.TryLoad(env, out h))
        {
            return h;
        }
        string packaged = Path.Combine(AppContext.BaseDirectory, "runtimes", PortableRid, "native", FileName);
        if (File.Exists(packaged) && NativeLibrary.TryLoad(packaged, out h))
        {
            return h;
        }
        if (NativeLibrary.TryLoad(FileName, assembly, path, out h))
        {
            return h;
        }
        throw new DllNotFoundException("cannot load the C library: set the environment variable "
            + EnvVar + " to the full path of the file " + FileName);
    }

    [LibraryImport(Lib, EntryPoint = "rm_sequences_totient")] internal static partial int Totient(ulong n, ulong* o, Detail* d);
    [LibraryImport(Lib, EntryPoint = "rm_sequences_mobius")] internal static partial int Mobius(ulong n, sbyte* o, Detail* d);
    [LibraryImport(Lib, EntryPoint = "rm_sequences_divisor_count")] internal static partial int DivisorCount(ulong n, ulong* o, Detail* d);
    [LibraryImport(Lib, EntryPoint = "rm_sequences_divisor_sigma")] internal static partial int DivisorSigma(uint k, ulong n, ulong* o, Detail* d);
    [LibraryImport(Lib, EntryPoint = "rm_sequences_omega")] internal static partial int Omega(ulong n, uint* o, Detail* d);
    [LibraryImport(Lib, EntryPoint = "rm_sequences_big_omega")] internal static partial int BigOmega(ulong n, uint* o, Detail* d);
    [LibraryImport(Lib, EntryPoint = "rm_sequences_binomial")] internal static partial int Binomial(ulong n, ulong k, ulong* o, Detail* d);
    [LibraryImport(Lib, EntryPoint = "rm_sequences_catalan")] internal static partial int Catalan(uint n, ulong* o, Detail* d);
    [LibraryImport(Lib, EntryPoint = "rm_sequences_bell")] internal static partial int Bell(uint n, ulong* o, Detail* d);
    [LibraryImport(Lib, EntryPoint = "rm_sequences_stirling2")] internal static partial int Stirling2(uint n, uint k, ulong* o, Detail* d);
    [LibraryImport(Lib, EntryPoint = "rm_sequences_stirling1")] internal static partial int Stirling1(uint n, uint k, ulong* o, Detail* d);
    [LibraryImport(Lib, EntryPoint = "rm_sequences_berlekamp_massey")] internal static partial int BerlekampMassey(ulong* seq, nuint seqLen, ulong p, ulong* o, nuint outLen, ulong* work, nuint workLen, nuint* written, Detail* d);
    [LibraryImport(Lib, EntryPoint = "rm_sequences_factorial")] internal static partial int Factorial(uint n, ulong* o, Detail* d);
    [LibraryImport(Lib, EntryPoint = "rm_sequences_double_factorial")] internal static partial int DoubleFactorial(uint n, ulong* o, Detail* d);
    [LibraryImport(Lib, EntryPoint = "rm_sequences_subfactorial")] internal static partial int Subfactorial(uint n, ulong* o, Detail* d);
    [LibraryImport(Lib, EntryPoint = "rm_sequences_polygonal")] internal static partial int Polygonal(uint s, ulong n, ulong* o, Detail* d);
    [LibraryImport(Lib, EntryPoint = "rm_sequences_pyramidal")] internal static partial int Pyramidal(uint s, ulong n, ulong* o, Detail* d);
    [LibraryImport(Lib, EntryPoint = "rm_sequences_polygonal_index")] internal static partial int PolygonalIndex(uint s, ulong x, ulong* o, int* found, Detail* d);
    [LibraryImport(Lib, EntryPoint = "rm_sequences_euler_transform")] internal static partial int EulerTransform(Int128* a, nuint aLen, Int128* o, nuint outLen, Int128* work, nuint workLen, Detail* d);
    [LibraryImport(Lib, EntryPoint = "rm_sequences_inverse_euler_transform")] internal static partial int InverseEulerTransform(Int128* a, nuint aLen, Int128* o, nuint outLen, Int128* work, nuint workLen, Detail* d);
    [LibraryImport(Lib, EntryPoint = "rm_sequences_fibonacci")] internal static partial int Fibonacci(uint n, ulong* o, Detail* d);
    [LibraryImport(Lib, EntryPoint = "rm_sequences_lucas")] internal static partial int Lucas(uint n, ulong* o, Detail* d);
    [LibraryImport(Lib, EntryPoint = "rm_sequences_fibonacci_into")] internal static partial int FibonacciInto(ulong* o, nuint outLen, Detail* d);
    [LibraryImport(Lib, EntryPoint = "rm_sequences_fibonacci_index")] internal static partial int FibonacciIndex(ulong lo, ulong hi, uint* o, int* found, Detail* d);
    [LibraryImport(Lib, EntryPoint = "rm_sequences_guess_linear_recurrence")] internal static partial int GuessLinearRecurrence(Int128* seq, nuint seqLen, Int128* o, nuint outLen, ulong* work, nuint workLen, nuint* written, int* found, Detail* d);
    [LibraryImport(Lib, EntryPoint = "rm_sequences_linear_recurrence_nth")] internal static partial int LinearRecurrenceNth(Int128* coeffs, nuint coeffsLen, Int128* init, nuint initLen, ulong n, Int128* work, nuint workLen, Int128* o, Detail* d);
    [LibraryImport(Lib, EntryPoint = "rm_sequences_linear_recurrence_nth_mod")] internal static partial int LinearRecurrenceNthMod(ulong* coeffs, nuint coeffsLen, ulong* init, nuint initLen, ulong n, ulong p, ulong* work, nuint workLen, ulong* o, Detail* d);
    [LibraryImport(Lib, EntryPoint = "rm_sequences_partitions_into")] internal static partial int PartitionsInto(ulong* o, nuint outLen, Detail* d);
    [LibraryImport(Lib, EntryPoint = "rm_sequences_distinct_partitions_into")] internal static partial int DistinctPartitionsInto(ulong* o, nuint outLen, Detail* d);
    [LibraryImport(Lib, EntryPoint = "rm_sequences_primes_into")] internal static partial int PrimesInto(ulong* o, nuint outLen, Detail* d);
    [LibraryImport(Lib, EntryPoint = "rm_sequences_prime_count_work_len")] internal static partial int PrimeCountWorkLen(ulong x, nuint* o, Detail* d);
    [LibraryImport(Lib, EntryPoint = "rm_sequences_prime_count")] internal static partial int PrimeCount(ulong x, ulong* work, nuint workLen, ulong* o, Detail* d);
    [LibraryImport(Lib, EntryPoint = "rm_sequences_is_prime_u128")] internal static partial int IsPrimeU128(UInt128 n, int* o, Detail* d);
    [LibraryImport(Lib, EntryPoint = "rm_sequences_factor")] internal static partial int Factor(ulong n, ulong* primes, uint* exponents, nuint outLen, nuint* written, Detail* d);
    [LibraryImport(Lib, EntryPoint = "rm_sequences_factor_u128")] internal static partial int FactorU128(UInt128 n, ulong maxSteps, UInt128* primes, uint* exponents, nuint outLen, nuint* written, UInt128* rest, Detail* d);
    [LibraryImport(Lib, EntryPoint = "rm_sequences_radical")] internal static partial int Radical(ulong n, ulong* o, Detail* d);
    [LibraryImport(Lib, EntryPoint = "rm_sequences_abc_quality")] internal static partial int AbcQuality(ulong a, ulong b, ulong c, double* o, Detail* d);
    [LibraryImport(Lib, EntryPoint = "rm_sequences_is_prime")] internal static partial int IsPrime(ulong n, int* o, Detail* d);
    [LibraryImport(Lib, EntryPoint = "rm_sequences_next_prime")] internal static partial int NextPrime(ulong n, ulong* o, Detail* d);
    [LibraryImport(Lib, EntryPoint = "rm_sequences_prev_prime")] internal static partial int PrevPrime(ulong n, ulong* o, Detail* d);
    [LibraryImport(Lib, EntryPoint = "rm_sequences_nth_prime")] internal static partial int NthPrime(uint n, ulong* o, Detail* d);
    [LibraryImport(Lib, EntryPoint = "rm_sequences_binomial_transform")] internal static partial int BinomialTransform(Int128* a, nuint aLen, Int128* o, nuint outLen, Detail* d);
    [LibraryImport(Lib, EntryPoint = "rm_sequences_inverse_binomial_transform")] internal static partial int InverseBinomialTransform(Int128* a, nuint aLen, Int128* o, nuint outLen, Detail* d);
    [LibraryImport(Lib, EntryPoint = "rm_sequences_mobius_transform")] internal static partial int MobiusTransform(Int128* a, nuint aLen, Int128* o, nuint outLen, Detail* d);
    [LibraryImport(Lib, EntryPoint = "rm_sequences_inverse_mobius_transform")] internal static partial int InverseMobiusTransform(Int128* a, nuint aLen, Int128* o, nuint outLen, Detail* d);
    [LibraryImport(Lib, EntryPoint = "rm_sequences_motzkin")] internal static partial int Motzkin(uint n, ulong* o, Detail* d);
    [LibraryImport(Lib, EntryPoint = "rm_sequences_motzkin_u128")] internal static partial int MotzkinU128(uint n, UInt128* o, Detail* d);
    [LibraryImport(Lib, EntryPoint = "rm_sequences_schroeder_large")] internal static partial int SchroederLarge(uint n, ulong* o, Detail* d);
    [LibraryImport(Lib, EntryPoint = "rm_sequences_schroeder_large_u128")] internal static partial int SchroederLargeU128(uint n, UInt128* o, Detail* d);
    [LibraryImport(Lib, EntryPoint = "rm_sequences_schroeder_small")] internal static partial int SchroederSmall(uint n, ulong* o, Detail* d);
    [LibraryImport(Lib, EntryPoint = "rm_sequences_schroeder_small_u128")] internal static partial int SchroederSmallU128(uint n, UInt128* o, Detail* d);
    [LibraryImport(Lib, EntryPoint = "rm_sequences_zigzag")] internal static partial int Zigzag(uint n, UInt128* work, nuint workLen, ulong* o, Detail* d);
    [LibraryImport(Lib, EntryPoint = "rm_sequences_zigzag_u128")] internal static partial int ZigzagU128(uint n, UInt128* work, nuint workLen, UInt128* o, Detail* d);
    [LibraryImport(Lib, EntryPoint = "rm_sequences_zigzag_work_len")] internal static partial int ZigzagWorkLen(uint n, nuint* o, Detail* d);
    [LibraryImport(Lib, EntryPoint = "rm_sequences_bernoulli")] internal static partial int Bernoulli(uint n, UInt128* work, nuint workLen, Int128* num, UInt128* den, Detail* d);
    [LibraryImport(Lib, EntryPoint = "rm_sequences_genocchi")] internal static partial int Genocchi(uint n, UInt128* work, nuint workLen, Int128* o, Detail* d);
    [LibraryImport(Lib, EntryPoint = "rm_sequences_error_kind")] internal static partial int ErrorKind(int code);
    [LibraryImport(Lib, EntryPoint = "rm_sequences_error_kind_name")] internal static partial IntPtr ErrorKindName(int code);
    [LibraryImport(Lib, EntryPoint = "rm_sequences_version")] internal static partial IntPtr Version();
}
