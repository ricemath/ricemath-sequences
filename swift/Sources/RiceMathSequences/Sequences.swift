import CRiceMathSequences

// Number theory ---------------------------------------------------------------------------

/// The Euler totient of `n`, for `n` of 1 or more.
public func totient(_ n: UInt64) throws -> UInt64 {
    try scalar { rm_sequences_totient(n, $0, $1) }
}

/// The Moebius sign of `n`: -1, 0 or 1.
public func mobius(_ n: UInt64) throws -> Int8 {
    var out: Int8 = 0
    var detail = Detail()
    let code = rm_sequences_mobius(n, &out, &detail)
    try check(code, detail)
    return out
}

/// The number of positive divisors of `n`.
public func divisorCount(_ n: UInt64) throws -> UInt64 {
    try scalar { rm_sequences_divisor_count(n, $0, $1) }
}

/// The sum of the `k`-th powers of the positive divisors of `n`.
public func divisorSigma(_ k: UInt32, _ n: UInt64) throws -> UInt64 {
    try scalar { rm_sequences_divisor_sigma(k, n, $0, $1) }
}

/// The number of distinct prime factors of `n`.
public func omega(_ n: UInt64) throws -> UInt32 {
    try scalar { rm_sequences_omega(n, $0, $1) }
}

/// The number of prime factors of `n`, with multiplicity.
public func bigOmega(_ n: UInt64) throws -> UInt32 {
    try scalar { rm_sequences_big_omega(n, $0, $1) }
}

/// The radical of `n`: the product of its distinct primes.
public func radical(_ n: UInt64) throws -> UInt64 {
    try scalar { rm_sequences_radical(n, $0, $1) }
}

/// A prime and its exponent in a factorisation.
public struct PrimeFactor: Sendable, Equatable {
    /// The prime.
    public let prime: UInt64
    /// The exponent of the prime.
    public let exponent: UInt32
}

/// The prime factors of `n`, in ascending order.
public func factor(_ n: UInt64) throws -> [PrimeFactor] {
    var primes = buffer(15, UInt64(0))
    var exponents = buffer(15, UInt32(0))
    var written = 0
    var detail = Detail()
    let code = rm_sequences_factor(n, &primes, &exponents, 15, &written, &detail)
    try check(code, detail)
    return (0..<written).map { PrimeFactor(prime: primes[$0], exponent: exponents[$0]) }
}

/// Tells if `n` is prime.
public func isPrime(_ n: UInt64) throws -> Bool {
    let r: Int32 = try scalar { rm_sequences_is_prime(n, $0, $1) }
    return r != 0
}

/// The smallest prime greater than `n`.
public func nextPrime(_ n: UInt64) throws -> UInt64 {
    try scalar { rm_sequences_next_prime(n, $0, $1) }
}

/// The largest prime less than `n`.
public func prevPrime(_ n: UInt64) throws -> UInt64 {
    try scalar { rm_sequences_prev_prime(n, $0, $1) }
}

/// The prime at the one-based index `n`.
public func nthPrime(_ n: UInt32) throws -> UInt64 {
    try scalar { rm_sequences_nth_prime(n, $0, $1) }
}

/// The number of primes that are at most `x`.
public func primeCount(_ x: UInt64) throws -> UInt64 {
    let workLen: Int = try scalar { rm_sequences_prime_count_work_len(x, $0, $1) }
    var work = buffer(workLen, UInt64(0))
    return try scalar { rm_sequences_prime_count(x, &work, workLen, $0, $1) }
}

/// The first `count` primes.
public func primesInto(count: Int) throws -> [UInt64] {
    try prefix(count, "count") { rm_sequences_primes_into($0, $1, $2) }
}

private func prefix(
    _ count: Int, _ name: String,
    _ body: (UnsafeMutablePointer<UInt64>, Int, UnsafeMutablePointer<Detail>) -> Int32
) throws -> [UInt64] {
    let n = try length(count, name)
    var out = buffer(n, UInt64(0))
    var detail = Detail()
    let code = body(&out, n, &detail)
    try check(code, detail)
    return Array(out.prefix(n))
}

/// The first `count` numbers of integer partitions.
public func partitionsInto(count: Int) throws -> [UInt64] {
    try prefix(count, "count") { rm_sequences_partitions_into($0, $1, $2) }
}

/// The first `count` numbers of partitions into distinct parts.
public func distinctPartitionsInto(count: Int) throws -> [UInt64] {
    try prefix(count, "count") { rm_sequences_distinct_partitions_into($0, $1, $2) }
}

/// The first `count` Fibonacci numbers.
public func fibonacciInto(count: Int) throws -> [UInt64] {
    try prefix(count, "count") { rm_sequences_fibonacci_into($0, $1, $2) }
}

// Counting --------------------------------------------------------------------------------

/// The binomial coefficient `n` over `k`.
public func binomial(_ n: UInt64, _ k: UInt64) throws -> UInt64 {
    try scalar { rm_sequences_binomial(n, k, $0, $1) }
}

/// The Catalan number C(n).
public func catalan(_ n: UInt32) throws -> UInt64 {
    try scalar { rm_sequences_catalan(n, $0, $1) }
}

/// The Bell number B(n).
public func bell(_ n: UInt32) throws -> UInt64 {
    try scalar { rm_sequences_bell(n, $0, $1) }
}

/// The Stirling number of the second kind.
public func stirling2(_ n: UInt32, _ k: UInt32) throws -> UInt64 {
    try scalar { rm_sequences_stirling2(n, k, $0, $1) }
}

/// The unsigned Stirling number of the first kind.
public func stirling1(_ n: UInt32, _ k: UInt32) throws -> UInt64 {
    try scalar { rm_sequences_stirling1(n, k, $0, $1) }
}

/// The factorial of `n`.
public func factorial(_ n: UInt32) throws -> UInt64 {
    try scalar { rm_sequences_factorial(n, $0, $1) }
}

/// The double factorial of `n`.
public func doubleFactorial(_ n: UInt32) throws -> UInt64 {
    try scalar { rm_sequences_double_factorial(n, $0, $1) }
}

/// The subfactorial of `n`.
public func subfactorial(_ n: UInt32) throws -> UInt64 {
    try scalar { rm_sequences_subfactorial(n, $0, $1) }
}

/// The `n`-th `s`-gonal number.
public func polygonal(_ s: UInt32, _ n: UInt64) throws -> UInt64 {
    try scalar { rm_sequences_polygonal(s, n, $0, $1) }
}

/// The `n`-th `s`-gonal pyramidal number.
public func pyramidal(_ s: UInt32, _ n: UInt64) throws -> UInt64 {
    try scalar { rm_sequences_pyramidal(s, n, $0, $1) }
}

/// The index of `x` among the `s`-gonal numbers, or `nil` when `x` is not one.
public func polygonalIndex(_ s: UInt32, _ x: UInt64) throws -> UInt64? {
    var out: UInt64 = 0
    var found: Int32 = 0
    var detail = Detail()
    let code = rm_sequences_polygonal_index(s, x, &out, &found, &detail)
    try check(code, detail)
    return found != 0 ? out : nil
}

/// The Fibonacci number F(n).
public func fibonacci(_ n: UInt32) throws -> UInt64 {
    try scalar { rm_sequences_fibonacci(n, $0, $1) }
}

/// The Lucas number L(n).
public func lucas(_ n: UInt32) throws -> UInt64 {
    try scalar { rm_sequences_lucas(n, $0, $1) }
}

/// The Motzkin number M(n).
public func motzkin(_ n: UInt32) throws -> UInt64 {
    try scalar { rm_sequences_motzkin(n, $0, $1) }
}

/// The Motzkin number M(n), in 128 bits.
public func motzkinWide(_ n: UInt32) throws -> UInt128 {
    var out: UInt128 = 0
    var detail = Detail()
    let code = rm_sequences_motzkin_u128(n, opaque(&out), &detail)
    try check(code, detail)
    return out
}

/// The large Schroeder number of `n`.
public func schroederLarge(_ n: UInt32) throws -> UInt64 {
    try scalar { rm_sequences_schroeder_large(n, $0, $1) }
}

/// The large Schroeder number of `n`, in 128 bits.
public func schroederLargeWide(_ n: UInt32) throws -> UInt128 {
    var out: UInt128 = 0
    var detail = Detail()
    let code = rm_sequences_schroeder_large_u128(n, opaque(&out), &detail)
    try check(code, detail)
    return out
}

/// The small Schroeder number of `n`.
public func schroederSmall(_ n: UInt32) throws -> UInt64 {
    try scalar { rm_sequences_schroeder_small(n, $0, $1) }
}

/// The small Schroeder number of `n`, in 128 bits.
public func schroederSmallWide(_ n: UInt32) throws -> UInt128 {
    var out: UInt128 = 0
    var detail = Detail()
    let code = rm_sequences_schroeder_small_u128(n, opaque(&out), &detail)
    try check(code, detail)
    return out
}

private func zigzagWork(_ n: UInt32) throws -> (work: [UInt128], length: Int) {
    let len: Int = try scalar { rm_sequences_zigzag_work_len(n, $0, $1) }
    return (buffer(len, UInt128(0)), len)
}

/// The zigzag (Euler up/down) number of `n`.
public func zigzag(_ n: UInt32) throws -> UInt64 {
    var (work, len) = try zigzagWork(n)
    return try scalar { rm_sequences_zigzag(n, opaque(&work), len, $0, $1) }
}

/// The zigzag (Euler up/down) number of `n`, in 128 bits.
public func zigzagWide(_ n: UInt32) throws -> UInt128 {
    var (work, len) = try zigzagWork(n)
    var out: UInt128 = 0
    var detail = Detail()
    let code = rm_sequences_zigzag_u128(n, opaque(&work), len, opaque(&out), &detail)
    try check(code, detail)
    return out
}

/// A fraction with an exact numerator and denominator.
public struct Fraction: Sendable, Equatable {
    /// The numerator.
    public let numerator: Int128
    /// The denominator, 1 or more.
    public let denominator: UInt128
}

/// The Bernoulli number B(n) as an exact fraction.
public func bernoulli(_ n: UInt32) throws -> Fraction {
    var (work, len) = try zigzagWork(n)
    var num: Int128 = 0
    var den: UInt128 = 0
    var detail = Detail()
    let code = rm_sequences_bernoulli(n, opaque(&work), len, opaque(&num), opaque(&den), &detail)
    try check(code, detail)
    return Fraction(numerator: num, denominator: den)
}

/// The Genocchi number G(n).
public func genocchi(_ n: UInt32) throws -> Int128 {
    var (work, len) = try zigzagWork(n)
    var out: Int128 = 0
    var detail = Detail()
    let code = rm_sequences_genocchi(n, opaque(&work), len, opaque(&out), &detail)
    try check(code, detail)
    return out
}

// Transforms ------------------------------------------------------------------------------

private func transform(
    _ a: [Int128], _ outLen: Int?, _ name: String,
    _ body: (OpaquePointer, Int, OpaquePointer, Int, UnsafeMutablePointer<Detail>) -> Int32
) throws -> [Int128] {
    let cap = try length(outLen ?? a.count, name)
    var input = padded(a, Int128(0))
    var out = buffer(cap, Int128(0))
    var detail = Detail()
    let code = input.withUnsafeMutableBufferPointer { src in
        body(opaque(src.baseAddress!), a.count, opaque(&out), cap, &detail)
    }
    try check(code, detail)
    return Array(out.prefix(a.count))
}

/// The binomial transform of `a`.
public func binomialTransform(_ a: [Int128], outLen: Int? = nil) throws -> [Int128] {
    try transform(a, outLen, "out_len") { rm_sequences_binomial_transform($0, $1, $2, $3, $4) }
}

/// The inverse binomial transform of `a`.
public func inverseBinomialTransform(_ a: [Int128], outLen: Int? = nil) throws -> [Int128] {
    try transform(a, outLen, "out_len") {
        rm_sequences_inverse_binomial_transform($0, $1, $2, $3, $4)
    }
}

/// The Moebius transform of `a`.
public func mobiusTransform(_ a: [Int128], outLen: Int? = nil) throws -> [Int128] {
    try transform(a, outLen, "out_len") { rm_sequences_mobius_transform($0, $1, $2, $3, $4) }
}

/// The inverse Moebius transform of `a`.
public func inverseMobiusTransform(_ a: [Int128], outLen: Int? = nil) throws -> [Int128] {
    try transform(a, outLen, "out_len") {
        rm_sequences_inverse_mobius_transform($0, $1, $2, $3, $4)
    }
}

private func eulerLike(
    _ a: [Int128], _ outLen: Int?, _ workLen: Int?,
    _ body: (OpaquePointer, Int, OpaquePointer, Int, OpaquePointer, Int,
             UnsafeMutablePointer<Detail>) -> Int32
) throws -> [Int128] {
    let cap = try length(outLen ?? a.count, "out_len")
    let wcap = try length(workLen ?? a.count, "work_len")
    var input = padded(a, Int128(0))
    var out = buffer(cap, Int128(0))
    var work = buffer(wcap, Int128(0))
    var detail = Detail()
    let code = input.withUnsafeMutableBufferPointer { src in
        body(opaque(src.baseAddress!), a.count, opaque(&out), cap, opaque(&work), wcap, &detail)
    }
    try check(code, detail)
    return Array(out.prefix(a.count))
}

/// The Euler transform of `a`.
public func eulerTransform(_ a: [Int128], outLen: Int? = nil, workLen: Int? = nil) throws -> [Int128] {
    try eulerLike(a, outLen, workLen) { rm_sequences_euler_transform($0, $1, $2, $3, $4, $5, $6) }
}

/// The inverse Euler transform of `a`.
public func inverseEulerTransform(
    _ a: [Int128], outLen: Int? = nil, workLen: Int? = nil
) throws -> [Int128] {
    try eulerLike(a, outLen, workLen) {
        rm_sequences_inverse_euler_transform($0, $1, $2, $3, $4, $5, $6)
    }
}

// Recurrences -----------------------------------------------------------------------------

/// The shortest recurrence of `seq` over the field with `p` elements.
public func berlekampMassey(
    _ seq: [UInt64], p: UInt64, outLen: Int? = nil, workLen: Int? = nil
) throws -> [UInt64] {
    let cap = try length(outLen ?? seq.count, "out_len")
    let wcap = try length(workLen ?? (2 * seq.count + 2), "work_len")
    var input = padded(seq, 0)
    var out = buffer(cap, UInt64(0))
    var work = buffer(wcap, UInt64(0))
    var written = 0
    var detail = Detail()
    let code = rm_sequences_berlekamp_massey(
        &input, seq.count, p, &out, cap, &work, wcap, &written, &detail)
    try check(code, detail)
    return Array(out.prefix(written))
}

/// The shortest integer linear recurrence of `seq`, or `nil` when none is found.
public func guessLinearRecurrence(
    _ seq: [Int128], outLen: Int? = nil, workLen: Int? = nil
) throws -> [Int128]? {
    let cap = try length(outLen ?? seq.count, "out_len")
    let wcap = try length(workLen ?? (5 * seq.count + 2), "work_len")
    var input = padded(seq, Int128(0))
    var out = buffer(cap, Int128(0))
    var work = buffer(wcap, UInt64(0))
    var written = 0
    var found: Int32 = 0
    var detail = Detail()
    let code = input.withUnsafeMutableBufferPointer { src in
        rm_sequences_guess_linear_recurrence(
            opaque(src.baseAddress!), seq.count, opaque(&out), cap, &work, wcap, &written, &found,
            &detail)
    }
    try check(code, detail)
    return found != 0 ? Array(out.prefix(written)) : nil
}

/// Term `n` of a linear recurrence with coefficients `coeffs` and first terms `initial`.
public func linearRecurrenceNth(
    coeffs: [Int128], initial: [Int128], n: UInt64, workLen: Int? = nil
) throws -> Int128 {
    let wcap = try length(workLen ?? coeffs.count, "work_len")
    var c = padded(coeffs, Int128(0))
    var i = padded(initial, Int128(0))
    var work = buffer(wcap, Int128(0))
    var out: Int128 = 0
    var detail = Detail()
    let code = c.withUnsafeMutableBufferPointer { cs in
        i.withUnsafeMutableBufferPointer { iv in
            rm_sequences_linear_recurrence_nth(
                opaque(cs.baseAddress!), coeffs.count, opaque(iv.baseAddress!), initial.count, n,
                opaque(&work), wcap, opaque(&out), &detail)
        }
    }
    try check(code, detail)
    return out
}

/// Term `n` of a linear recurrence, modulo `p`.
public func linearRecurrenceNthMod(
    coeffs: [UInt64], initial: [UInt64], n: UInt64, p: UInt64, workLen: Int? = nil
) throws -> UInt64 {
    let wcap = try length(workLen ?? coeffs.count, "work_len")
    var c = padded(coeffs, 0)
    var i = padded(initial, 0)
    var work = buffer(wcap, UInt64(0))
    return try scalar {
        rm_sequences_linear_recurrence_nth_mod(
            &c, coeffs.count, &i, initial.count, n, p, &work, wcap, $0, $1)
    }
}

// Reals and version -----------------------------------------------------------------------

/// The quality of the abc triple: ln(c) / ln(radical(a b c)). The result has no unit.
public func abcQuality(_ a: UInt64, _ b: UInt64, _ c: UInt64) throws -> Double {
    var out: Double = 0
    var detail = Detail()
    let code = rm_sequences_abc_quality(a, b, c, &out, &detail)
    try check(code, detail)
    return out
}

/// The quality of the abc triple as a `Float`. The library works in `Double`; this rounds once.
public func abcQuality(_ a: UInt64, _ b: UInt64, _ c: UInt64, as _: Float.Type) throws -> Float {
    Float(try abcQuality(a, b, c))
}

/// The version text of the core library.
public func libraryVersion() -> String {
    String(cString: rm_sequences_version())
}
