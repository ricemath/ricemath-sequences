import com.ricemath.sequences.kotlin.ErrorKind
import com.ricemath.sequences.kotlin.Sequences
import com.ricemath.sequences.kotlin.SequencesException
import java.math.BigInteger
import java.nio.file.Files
import java.nio.file.Path
import kotlin.system.exitProcess

private val U64: BigInteger = BigInteger.ONE.shiftLeft(64).subtract(BigInteger.ONE)
private val U32: BigInteger = BigInteger.ONE.shiftLeft(32).subtract(BigInteger.ONE)
private var failures = 0

private fun fail(message: String) {
    failures++
    println("FAIL: $message")
}

private fun check(ok: Boolean, what: String) {
    if (!ok) fail(what)
}

private fun <T> same(want: T, got: T, what: String) {
    if (want != got) fail("$what: want $want, got $got")
}

private fun camel(snake: String): String {
    val b = StringBuilder()
    var up = false
    for (c in snake) {
        if (c == '_') up = true else { b.append(if (up) c.uppercaseChar() else c); up = false }
    }
    return b.toString()
}

private fun headerNames(header: Path): List<String> =
    Regex("(?m)^[^#\\n]* rm_sequences_([a-z0-9_]+)\\(").findAll(Files.readString(header))
        .map { it.groupValues[1] }.distinct().toList()

private fun coverage(args: List<String>) {
    val header = Path.of(args.getOrElse(0) { "capi/include/ricemath_sequences.h" })
    val tsv = Path.of(args.getOrElse(1) { "kotlin/not-in-this-package.tsv" })
    val names = headerNames(header)
    check(names.isNotEmpty(), "the headers list no function")
    val methods = Sequences::class.java.declaredMethods.map { it.name }.toSet()
    val reasons = Files.readAllLines(tsv).filter { it.isNotBlank() }.associate {
        val cols = it.split("\t")
        check(cols.size == 2 && cols[1].isNotBlank(), "bad line in not-in-this-package.tsv: $it")
        cols[0] to cols.getOrElse(1) { "" }
    }
    for (name in names) {
        if (name in reasons) continue
        check(camel(name) in methods, "$name has no Kotlin call and no line in not-in-this-package.tsv")
    }
    for (name in reasons.keys) {
        check(name in names, "$name is in not-in-this-package.tsv but not in the headers")
    }
    for ((name, reason) in reasons) println("no Kotlin call for $name: $reason")
    println("coverage: ${names.size} names read from the headers")
}

private fun split(s: String): List<String> {
    val r = ArrayList<String>()
    var depth = 0
    var start = 0
    for ((i, c) in s.withIndex()) {
        if (c == '[') depth++
        else if (c == ']') depth--
        else if (c == ';' && depth == 0) { r.add(s.substring(start, i)); start = i + 1 }
    }
    r.add(s.substring(start))
    return r
}

private fun list(s: String): Array<BigInteger> {
    val body = s.substring(1, s.length - 1)
    return if (body.isEmpty()) emptyArray() else body.split(",").map { BigInteger(it) }.toTypedArray()
}

private fun list64(s: String): LongArray = list(s).map { it.toLong() }.toLongArray()
private fun text(v: Array<BigInteger>): String = v.joinToString(",", "[", "]")
private fun text(v: LongArray): String = v.joinToString(",", "[", "]") { java.lang.Long.toUnsignedString(it) }
private fun u(v: Long): String = java.lang.Long.toUnsignedString(v)
private fun l(s: String): Long = java.lang.Long.parseUnsignedLong(s)
private fun i(s: String): Int = Integer.parseUnsignedInt(s)

private fun run(fn: String, a: List<String>): String = when (fn) {
    "totient" -> u(Sequences.totient(l(a[0])))
    "mobius" -> Sequences.mobius(l(a[0])).toString()
    "divisor_count" -> u(Sequences.divisorCount(l(a[0])))
    "divisor_sigma" -> u(Sequences.divisorSigma(i(a[0]), l(a[1])))
    "omega" -> Sequences.omega(l(a[0])).toString()
    "big_omega" -> Sequences.bigOmega(l(a[0])).toString()
    "binomial" -> u(Sequences.binomial(l(a[0]), l(a[1])))
    "catalan" -> u(Sequences.catalan(i(a[0])))
    "bell" -> u(Sequences.bell(i(a[0])))
    "stirling2" -> u(Sequences.stirling2(i(a[0]), i(a[1])))
    "stirling1" -> u(Sequences.stirling1(i(a[0]), i(a[1])))
    "factorial" -> u(Sequences.factorial(i(a[0])))
    "double_factorial" -> u(Sequences.doubleFactorial(i(a[0])))
    "subfactorial" -> u(Sequences.subfactorial(i(a[0])))
    "polygonal" -> u(Sequences.polygonal(i(a[0]), l(a[1])))
    "pyramidal" -> u(Sequences.pyramidal(i(a[0]), l(a[1])))
    "polygonal_index" -> Sequences.polygonalIndex(i(a[0]), l(a[1]))?.let { u(it) } ?: "none"
    "fibonacci" -> u(Sequences.fibonacci(i(a[0])))
    "lucas" -> u(Sequences.lucas(i(a[0])))
    "fibonacci_index" -> Sequences.fibonacciIndex(BigInteger(a[0]))?.let { Integer.toUnsignedString(it) } ?: "none"
    "fibonacci_into", "partitions_into", "distinct_partitions_into", "primes_into" -> {
        val out = LongArray(a[0].toInt())
        when (fn) {
            "fibonacci_into" -> Sequences.fibonacciInto(out)
            "partitions_into" -> Sequences.partitionsInto(out)
            "distinct_partitions_into" -> Sequences.distinctPartitionsInto(out)
            else -> Sequences.primesInto(out)
        }
        text(out)
    }
    "is_prime" -> Sequences.isPrime(l(a[0])).toString()
    "next_prime" -> u(Sequences.nextPrime(l(a[0])))
    "prev_prime" -> u(Sequences.prevPrime(l(a[0])))
    "nth_prime" -> u(Sequences.nthPrime(i(a[0])))
    "binomial_transform" -> text(Sequences.binomialTransform(list(a[0]), a[1].toInt()))
    "inverse_binomial_transform" -> text(Sequences.inverseBinomialTransform(list(a[0]), a[1].toInt()))
    "mobius_transform" -> text(Sequences.mobiusTransform(list(a[0]), a[1].toInt()))
    "inverse_mobius_transform" -> text(Sequences.inverseMobiusTransform(list(a[0]), a[1].toInt()))
    "euler_transform" -> text(Sequences.eulerTransform(list(a[0]), outLen = a[1].toInt(), workLen = a[2].toInt()))
    "inverse_euler_transform" ->
        text(Sequences.inverseEulerTransform(list(a[0]), outLen = a[1].toInt(), workLen = a[2].toInt()))
    "berlekamp_massey" -> {
        val r = Sequences.berlekampMassey(list64(a[0]), l(a[1]), a[2].toInt(), a[3].toInt())
        "${r.size};${text(r)}"
    }
    "guess_linear_recurrence" -> {
        val r = Sequences.guessLinearRecurrence(list(a[0]), a[1].toInt(), a[2].toInt())
        if (r == null) "none" else "${r.size};${text(r)}"
    }
    "linear_recurrence_nth" ->
        Sequences.linearRecurrenceNth(list(a[0]), list(a[1]), l(a[2]), a[3].toInt()).toString()
    "linear_recurrence_nth_mod" ->
        u(Sequences.linearRecurrenceNthMod(list64(a[0]), list64(a[1]), l(a[2]), l(a[3]), a[4].toInt()))
    else -> throw IllegalArgumentException("unknown function $fn")
}

private fun fits(s: String, max: BigInteger): Boolean {
    val v = BigInteger(s)
    return v.signum() >= 0 && v <= max
}

private fun inRange(fn: String, a: List<String>): Boolean {
    for ((idx, s) in a.withIndex()) {
        if (s.startsWith("[") || fn == "fibonacci_index") continue
        val u32 = when (fn) {
            "divisor_sigma", "polygonal", "pyramidal", "polygonal_index" -> idx == 0
            "catalan", "bell", "stirling1", "stirling2", "factorial", "double_factorial",
            "subfactorial", "fibonacci", "lucas", "nth_prime" -> true
            else -> false
        }
        val buffer = fn.endsWith("_into") || fn.endsWith("transform") ||
            (fn == "berlekamp_massey" && idx >= 2) ||
            (fn == "guess_linear_recurrence" && idx >= 1) ||
            (fn.startsWith("linear_recurrence_nth") && idx == a.size - 1)
        val max = if (buffer) BigInteger.valueOf(Int.MAX_VALUE.toLong()) else if (u32) U32 else U64
        if (!fits(s, max)) return false
    }
    return true
}

private fun beyondU64(fn: String, want: String): Boolean {
    if (fn.endsWith("transform") || fn == "guess_linear_recurrence" || fn == "linear_recurrence_nth") return false
    return want.split(Regex("[^0-9]+")).any { it.isNotEmpty() && BigInteger(it) > U64 }
}

private var rows = 0
private var skipped = 0

private fun row(line: String, number: Int) {
    val c = line.split("\t")
    val fn = c[0]
    val args = split(c[1])
    val error = c[2]
    val want = c[3]
    if (!inRange(fn, args)) { skipped++; return }
    rows++
    val what = "row $number $fn(${c[1]})"
    val got = try {
        run(fn, args)
    } catch (e: SequencesException) {
        when {
            error == "-" && e.kind() == ErrorKind.OVERFLOW && beyondU64(fn, want) -> {}
            error == "Overflow" -> same(ErrorKind.OVERFLOW, e.kind(), what)
            error == "NoValue" -> same(ErrorKind.NO_VALUE, e.kind(), what)
            error.startsWith("InvalidInput:") -> {
                same(ErrorKind.INVALID_INPUT, e.kind(), what)
                same(error.substring("InvalidInput:".length), e.field(), "$what field")
            }
            else -> fail("$what: unexpected ${e.message}")
        }
        return
    }
    if (error != "-") fail("$what: want error $error, got $got") else same(want, got, what)
}

private fun replay(args: List<String>) {
    val table = Path.of(args.getOrElse(0) { "tests/fixtures/values.tsv" })
    for ((idx, line) in Files.readAllLines(table).withIndex()) {
        if (line.startsWith("#") || line.startsWith("function\t") || line.isBlank()) continue
        row(line, idx + 1)
    }
    check(rows > 1500, "too few replayed rows: $rows")
    println("replayed $rows rows, $skipped beyond the C argument types")
    println("Every result is an exact integer, so the tolerance is zero. The C library has no float form: no float replay.")
    println("Functions with no replay data in the table: ${noReplay(table)}")
}

private fun noReplay(table: Path): String {
    val seen = Files.readAllLines(table).filter { !it.startsWith("#") && it.isNotBlank() }
        .map { it.substringBefore('\t') }.toSet()
    val missing = headerNames(Path.of("capi/include/ricemath_sequences.h")).filter { it !in seen }
    return missing.joinToString(", ") + " (their exact values are not in the table; the named tests cover the rest)"
}

private fun thrown(block: () -> Unit): SequencesException? {
    try { block() } catch (e: SequencesException) { return e }
    fail("no exception")
    return null
}

private fun errors() {
    var e = thrown { Sequences.totient(0) }
    same(ErrorKind.INVALID_INPUT, e?.kind(), "totient(0) kind")
    same("n", e?.field(), "totient(0) field")
    same(1, e?.position(), "totient(0) position")
    check(e?.reason()?.isNotEmpty() == true, "reason text")
    e = thrown { Sequences.factorial(40) }
    same(ErrorKind.OVERFLOW, e?.kind(), "factorial(40) kind")
    e = thrown { Sequences.berlekampMassey(longArrayOf(1, 2, 3, 4), 97, outLen = 3, workLen = 10) }
    same("out", e?.field(), "buffer field")
    e = thrown { Sequences.binomialTransform(arrayOf(BigInteger.ONE.shiftLeft(127))) }
    same(ErrorKind.INVALID_INPUT, e?.kind(), "128-bit range")
    e = thrown { Sequences.fibonacciIndex(BigInteger.valueOf(-1)) }
    same(ErrorKind.INVALID_INPUT, e?.kind(), "negative u128")
    e = thrown { Sequences.eulerTransform(arrayOf(BigInteger.ONE), outLen = 2) }
    check(e == null, "an IllegalArgumentException is expected, not a library error")
    same(2L, Sequences.totient(6), "totient(6) after errors")
    check(Sequences.version().isNotEmpty(), "version text")
    same(Fraction0, Sequences.bernoulli(0).denominator().toString(), "bernoulli(0) denominator")
    same(10L, Sequences.binomial(5, 2), "binomial(5, 2)")
    same(null, Sequences.fibonacciIndex(BigInteger.valueOf(4)), "4 is not Fibonacci")
    println("errors: done")
}

private const val Fraction0 = "1"

private fun page(args: List<String>) {
    val text = Files.readString(Path.of(args.getOrElse(0) { "kotlin/README.md" }))
    check(!text.contains("<!-- package: in preparation -->"), "the page says: in preparation")
    for (h in listOf("## Install", "## Example", "## How to read an error", "## Functions", "## Release notes")) {
        check(text.contains("\n$h\n"), "the page has no section $h")
    }
    check(text.contains("```kotlin") && text.contains("Output:"), "the page has no example with its output")
    val names = headerNames(Path.of("capi/include/ricemath_sequences.h"))
    for (name in names) {
        check(text.contains("`${camel(name)}`") || text.contains("`$name`"), "$name is not on the page")
    }
    println("page: ok")
}

fun main(args: Array<String>) {
    val rest = args.drop(1)
    when (args.firstOrNull()) {
        "coverage" -> coverage(rest)
        "replay" -> replay(rest)
        "errors" -> errors()
        "page" -> page(rest)
        "probe" -> {
            try { Sequences.totient(6) } catch (e: SequencesException) { println("${e.kind()} ${e.message}") }
            return
        }
        else -> throw IllegalArgumentException("test name: coverage, replay, errors or page")
    }
    if (failures > 0) {
        println("${args[0]}: $failures failures")
        exitProcess(1)
    }
    println("${args[0]}: ok")
}
