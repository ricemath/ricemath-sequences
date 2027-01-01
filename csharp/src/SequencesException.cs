using System.Runtime.InteropServices;
using System.Text;

namespace RiceMath.Sequences;

/// <summary>The kind of an error of the C library.</summary>
public enum ErrorKind
{
    /// <summary>An argument is outside the domain of the function.</summary>
    InvalidInput = 1,

    /// <summary>The result does not fit the result type.</summary>
    Overflow = 2,

    /// <summary>The function has no value for this input.</summary>
    NoValue = 3,

    /// <summary>A pointer was null.</summary>
    NullPointer = 4,

    /// <summary>The library stopped on an internal fault.</summary>
    Panic = 5,

    /// <summary>The kind is not known to this binding.</summary>
    UnknownError = 6,
}

/// <summary>The one exception of the library. It holds the error kind and the error detail.</summary>
public sealed class SequencesException : Exception
{
    internal unsafe SequencesException(int code, Detail* d)
        : base(Describe(code, d))
    {
        int kind = Native.ErrorKind(code);
        Kind = kind >= 1 && kind <= 6 ? (ErrorKind)kind : ErrorKind.UnknownError;
        Position = code >> 8;
        Field = Text(d->Field, 32);
        Reason = Text(d->Reason, 128);
        uint set = d->Set;
        Expected = (set & 1) != 0 ? d->Expected : null;
        Found = (set & 2) != 0 ? d->Found : null;
        Index = (set & 4) != 0 ? d->Index : null;
        ExpectedValue = (set & 8) != 0 ? d->ExpectedValue : null;
        FoundValue = (set & 16) != 0 ? d->FoundValue : null;
    }

    /// <summary>The kind of the error.</summary>
    public ErrorKind Kind { get; }

    /// <summary>The one-based position of the parameter at fault, or 0.</summary>
    public int Position { get; }

    /// <summary>The name of the parameter at fault, or an empty text.</summary>
    public string Field { get; }

    /// <summary>The reason given by the library.</summary>
    public string Reason { get; }

    /// <summary>The expected whole number, when the library gives one.</summary>
    public ulong? Expected { get; }

    /// <summary>The whole number found, when the library gives one.</summary>
    public ulong? Found { get; }

    /// <summary>The index at fault, when the library gives one.</summary>
    public ulong? Index { get; }

    /// <summary>The expected real value, when the library gives one.</summary>
    public double? ExpectedValue { get; }

    /// <summary>The real value found, when the library gives one.</summary>
    public double? FoundValue { get; }

    private static unsafe string Text(byte* p, int max)
    {
        int n = 0;
        while (n < max && p[n] != 0)
        {
            n++;
        }
        return Encoding.UTF8.GetString(p, n);
    }

    private static unsafe string Describe(int code, Detail* d)
    {
        string name = Marshal.PtrToStringUTF8(Native.ErrorKindName(code)) ?? "unknown";
        return name + ": " + Text(d->Field, 32) + ": " + Text(d->Reason, 128);
    }
}

/// <summary>The result of the 128-bit prime test.</summary>
public enum PrimeClass
{
    /// <summary>Not prime (exact).</summary>
    Composite = 0,

    /// <summary>Prime (exact).</summary>
    Prime = 1,

    /// <summary>Passed the Baillie-PSW test; no proof.</summary>
    ProbablePrime = 2,
}
