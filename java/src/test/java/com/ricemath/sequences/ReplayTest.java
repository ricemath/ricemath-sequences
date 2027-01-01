package com.ricemath.sequences;

import java.io.IOException;
import java.math.BigInteger;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.List;
import java.util.Optional;
import java.util.OptionalInt;
import java.util.OptionalLong;

/**
 * Replays the shared table of exact results (default tests/fixtures/values.tsv). Every result is an
 * exact integer, so there is no tolerance: each difference fails. Run: ReplayTest [table].
 */
public final class ReplayTest {
    private static final BigInteger U64 = BigInteger.ONE.shiftLeft(64).subtract(BigInteger.ONE);
    private static final BigInteger U32 = BigInteger.ONE.shiftLeft(32).subtract(BigInteger.ONE);
    private static int rows;
    private static int skipped;

    private ReplayTest() {
    }

    private static List<String> split(String s) {
        List<String> r = new ArrayList<>();
        int depth = 0;
        int start = 0;
        for (int i = 0; i < s.length(); i++) {
            char c = s.charAt(i);
            if (c == '[') {
                depth++;
            } else if (c == ']') {
                depth--;
            } else if (c == ';' && depth == 0) {
                r.add(s.substring(start, i));
                start = i + 1;
            }
        }
        r.add(s.substring(start));
        return r;
    }

    private static BigInteger[] list(String s) {
        String body = s.substring(1, s.length() - 1);
        if (body.isEmpty()) {
            return new BigInteger[0];
        }
        return Arrays.stream(body.split(",")).map(BigInteger::new).toArray(BigInteger[]::new);
    }

    private static long[] list64(String s) {
        return Arrays.stream(list(s)).mapToLong(BigInteger::longValue).toArray();
    }

    private static String text(BigInteger[] v) {
        return Arrays.toString(v).replace(" ", "");
    }

    private static String text(long[] v) {
        return "[" + String.join(",", Arrays.stream(v).mapToObj(Long::toUnsignedString)
                .toArray(String[]::new)) + "]";
    }

    private static String u(long v) {
        return Long.toUnsignedString(v);
    }

    private static boolean fits(String s, BigInteger max) {
        BigInteger v = new BigInteger(s);
        return v.signum() >= 0 && v.compareTo(max) <= 0;
    }

    /** Returns the text of the result, in the notation of the table's o column. */
    private static String run(String fn, List<String> a) {
        switch (fn) {
            case "totient": return u(Sequences.totient(Long.parseUnsignedLong(a.get(0))));
            case "mobius": return String.valueOf(Sequences.mobius(Long.parseUnsignedLong(a.get(0))));
            case "divisor_count": return u(Sequences.divisorCount(Long.parseUnsignedLong(a.get(0))));
            case "divisor_sigma":
                return u(Sequences.divisorSigma(Integer.parseUnsignedInt(a.get(0)),
                        Long.parseUnsignedLong(a.get(1))));
            case "omega": return String.valueOf(Sequences.omega(Long.parseUnsignedLong(a.get(0))));
            case "big_omega":
                return String.valueOf(Sequences.bigOmega(Long.parseUnsignedLong(a.get(0))));
            case "binomial":
                return u(Sequences.binomial(Long.parseUnsignedLong(a.get(0)),
                        Long.parseUnsignedLong(a.get(1))));
            case "catalan": return u(Sequences.catalan(Integer.parseUnsignedInt(a.get(0))));
            case "bell": return u(Sequences.bell(Integer.parseUnsignedInt(a.get(0))));
            case "stirling2":
                return u(Sequences.stirling2(Integer.parseUnsignedInt(a.get(0)),
                        Integer.parseUnsignedInt(a.get(1))));
            case "stirling1":
                return u(Sequences.stirling1(Integer.parseUnsignedInt(a.get(0)),
                        Integer.parseUnsignedInt(a.get(1))));
            case "factorial": return u(Sequences.factorial(Integer.parseUnsignedInt(a.get(0))));
            case "double_factorial":
                return u(Sequences.doubleFactorial(Integer.parseUnsignedInt(a.get(0))));
            case "subfactorial": return u(Sequences.subfactorial(Integer.parseUnsignedInt(a.get(0))));
            case "polygonal":
                return u(Sequences.polygonal(Integer.parseUnsignedInt(a.get(0)),
                        Long.parseUnsignedLong(a.get(1))));
            case "pyramidal":
                return u(Sequences.pyramidal(Integer.parseUnsignedInt(a.get(0)),
                        Long.parseUnsignedLong(a.get(1))));
            case "polygonal_index": {
                OptionalLong r = Sequences.polygonalIndex(Integer.parseUnsignedInt(a.get(0)),
                        Long.parseUnsignedLong(a.get(1)));
                return r.isPresent() ? u(r.getAsLong()) : "none";
            }
            case "fibonacci": return u(Sequences.fibonacci(Integer.parseUnsignedInt(a.get(0))));
            case "lucas": return u(Sequences.lucas(Integer.parseUnsignedInt(a.get(0))));
            case "fibonacci_index": {
                OptionalInt r = Sequences.fibonacciIndex(new BigInteger(a.get(0)));
                return r.isPresent() ? Integer.toUnsignedString(r.getAsInt()) : "none";
            }
            case "fibonacci_into":
            case "partitions_into":
            case "distinct_partitions_into":
            case "primes_into": {
                long[] out = new long[Integer.parseInt(a.get(0))];
                switch (fn) {
                    case "fibonacci_into": Sequences.fibonacciInto(out); break;
                    case "partitions_into": Sequences.partitionsInto(out); break;
                    case "distinct_partitions_into": Sequences.distinctPartitionsInto(out); break;
                    default: Sequences.primesInto(out); break;
                }
                return text(out);
            }
            case "is_prime": return String.valueOf(Sequences.isPrime(Long.parseUnsignedLong(a.get(0))));
            case "next_prime": return u(Sequences.nextPrime(Long.parseUnsignedLong(a.get(0))));
            case "prev_prime": return u(Sequences.prevPrime(Long.parseUnsignedLong(a.get(0))));
            case "nth_prime": return u(Sequences.nthPrime(Integer.parseUnsignedInt(a.get(0))));
            case "binomial_transform":
                return text(Sequences.binomialTransform(list(a.get(0)), Integer.parseInt(a.get(1))));
            case "inverse_binomial_transform":
                return text(Sequences.inverseBinomialTransform(list(a.get(0)),
                        Integer.parseInt(a.get(1))));
            case "mobius_transform":
                return text(Sequences.mobiusTransform(list(a.get(0)), Integer.parseInt(a.get(1))));
            case "inverse_mobius_transform":
                return text(Sequences.inverseMobiusTransform(list(a.get(0)),
                        Integer.parseInt(a.get(1))));
            case "euler_transform":
                return text(Sequences.eulerTransform(list(a.get(0)), Integer.parseInt(a.get(1)),
                        Integer.parseInt(a.get(2))));
            case "inverse_euler_transform":
                return text(Sequences.inverseEulerTransform(list(a.get(0)),
                        Integer.parseInt(a.get(1)), Integer.parseInt(a.get(2))));
            case "berlekamp_massey": {
                long[] r = Sequences.berlekampMassey(list64(a.get(0)),
                        Long.parseUnsignedLong(a.get(1)), Integer.parseInt(a.get(2)),
                        Integer.parseInt(a.get(3)));
                return r.length + ";" + text(r);
            }
            case "guess_linear_recurrence": {
                Optional<BigInteger[]> r = Sequences.guessLinearRecurrence(list(a.get(0)),
                        Integer.parseInt(a.get(1)), Integer.parseInt(a.get(2)));
                return r.isPresent() ? r.get().length + ";" + text(r.get()) : "none";
            }
            case "linear_recurrence_nth":
                return Sequences.linearRecurrenceNth(list(a.get(0)), list(a.get(1)),
                        Long.parseUnsignedLong(a.get(2)), Integer.parseInt(a.get(3))).toString();
            case "linear_recurrence_nth_mod":
                return u(Sequences.linearRecurrenceNthMod(list64(a.get(0)), list64(a.get(1)),
                        Long.parseUnsignedLong(a.get(2)), Long.parseUnsignedLong(a.get(3)),
                        Integer.parseInt(a.get(4))));
            default:
                throw new IllegalArgumentException("unknown function " + fn);
        }
    }

    /** Tells if the arguments fit the C types; a row beyond them is out of the C range. */
    private static boolean inRange(String fn, List<String> a) {
        for (int i = 0; i < a.size(); i++) {
            String s = a.get(i);
            if (s.startsWith("[") || fn.equals("fibonacci_index")) {
                continue;
            }
            boolean u32 = switch (fn) {
                case "divisor_sigma", "polygonal", "pyramidal", "polygonal_index" -> i == 0;
                case "catalan", "bell", "stirling1", "stirling2", "factorial", "double_factorial",
                     "subfactorial", "fibonacci", "lucas", "nth_prime" -> true;
                default -> false;
            };
            boolean buffer = fn.endsWith("_into") || fn.endsWith("transform")
                    || (fn.equals("berlekamp_massey") && i >= 2)
                    || (fn.equals("guess_linear_recurrence") && i >= 1)
                    || (fn.startsWith("linear_recurrence_nth") && i == a.size() - 1);
            BigInteger max = buffer ? BigInteger.valueOf(Integer.MAX_VALUE) : u32 ? U32 : U64;
            if (!fits(s, max)) {
                return false;
            }
        }
        return true;
    }

    /** A 64-bit function must give Overflow when the exact value is above u64::MAX. */
    private static boolean beyondU64(String fn, String want) {
        boolean wide = fn.endsWith("transform") || fn.equals("guess_linear_recurrence")
                || fn.equals("linear_recurrence_nth");
        if (wide) {
            return false;
        }
        for (String number : want.split("[^0-9]+")) {
            if (!number.isEmpty() && new BigInteger(number).compareTo(U64) > 0) {
                return true;
            }
        }
        return false;
    }

    private static void row(String line, int number) {
        String[] c = line.split("\t", -1);
        String fn = c[0];
        List<String> args = split(c[1]);
        String error = c[2];
        String want = c[3];
        if (!inRange(fn, args)) {
            skipped++;
            return;
        }
        rows++;
        String what = "row " + number + " " + fn + "(" + c[1] + ")";
        String got;
        try {
            got = run(fn, args);
        } catch (SequencesException e) {
            if (error.equals("-") && e.kind() == ErrorKind.OVERFLOW && beyondU64(fn, want)) {
                return;
            }
            if (error.equals("Overflow")) {
                Check.equal(ErrorKind.OVERFLOW, e.kind(), what);
            } else if (error.equals("NoValue")) {
                Check.equal(ErrorKind.NO_VALUE, e.kind(), what);
            } else if (error.startsWith("InvalidInput:")) {
                Check.equal(ErrorKind.INVALID_INPUT, e.kind(), what);
                Check.equal(error.substring("InvalidInput:".length()), e.field(), what + " field");
            } else {
                Check.fail(what + ": unexpected " + e.getMessage());
            }
            return;
        }
        if (!error.equals("-")) {
            // A u64 result above u64::MAX is expected as Overflow; the C library cannot give it.
            Check.fail(what + ": want error " + error + ", got " + got);
            return;
        }
        Check.equal(want, got, what);
    }

    /** Runs the replay. */
    public static void main(String[] args) throws IOException {
        Path table = Path.of(args.length > 0 ? args[0] : "tests/fixtures/values.tsv");
        List<String> lines = Files.readAllLines(table);
        int n = 0;
        for (String line : lines) {
            n++;
            if (line.startsWith("#") || line.startsWith("function\t") || line.isBlank()) {
                continue;
            }
            row(line, n);
        }
        Check.isTrue(rows > 1500, "too few replayed rows: " + rows);
        System.out.println("replayed " + rows + " rows, " + skipped + " beyond the C argument types");
        FactorReplayTest.run();
        Check.finish("ReplayTest", rows);
    }
}
