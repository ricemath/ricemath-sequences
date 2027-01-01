package com.ricemath.sequences;

import java.io.IOException;
import java.math.BigInteger;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.List;
import java.util.regex.Matcher;
import java.util.regex.Pattern;

/** Replays the factor and prime-count references as part of ReplayTest. */
final class FactorReplayTest {
    private FactorReplayTest() { }

    // The reference arguments use integer literals, products and nonnegative integer powers.
    private static BigInteger integer(String expression) {
        BigInteger result = BigInteger.ONE;
        for (String term : expression.split("\\*")) {
            String value = term.strip().replace("_u64", "").replace("_", "");
            int power = value.indexOf(".pow(");
            BigInteger factor = power < 0 ? new BigInteger(value)
                    : new BigInteger(value.substring(0, power)).pow(
                            Integer.parseInt(value.substring(power + 5, value.length() - 1)));
            result = result.multiply(factor);
        }
        return result;
    }

    private static void factors(String expected, List<Sequences.PrimeFactor> got, String what) {
        Matcher pairs = Pattern.compile("\\((\\d+), (\\d+)\\)").matcher(expected);
        int count = 0;
        while (pairs.find()) {
            BigInteger prime = new BigInteger(pairs.group(1));
            if (prime.signum() != 0) {
                Check.isTrue(count < got.size(), what + " missing factor " + count);
                if (count < got.size()) {
                    Check.equal(prime, got.get(count).prime(), what + " prime " + count);
                    Check.equal(Integer.valueOf(pairs.group(2)), got.get(count).exponent(),
                            what + " exponent " + count);
                }
                count++;
            }
        }
        Check.equal(count, got.size(), what + " factor count");
    }

    private static void invalid(Runnable call, String what) {
        try {
            call.run();
            Check.fail(what + " accepted invalid input");
        } catch (SequencesException e) {
            Check.equal(ErrorKind.INVALID_INPUT, e.kind(), what);
        }
    }

    static void run() throws IOException {
        int rows = 0;
        // Given generated reference rows, when Java calls the C functions, then each result agrees.
        for (String line : Files.readAllLines(Path.of("tests/data/plain_api.tsv"))) {
            String[] columns = line.split("\t");
            int open = columns[0].indexOf('(');
            String name = columns[0].substring(0, open);
            if (!List.of("factor_from", "factor_u128_from", "is_prime_u128", "radical",
                    "abc_quality", "prime_count_pin", "prime_count_work_len").contains(name)) {
                continue;
            }
            String[] args = columns[0].substring(open + 1, columns[0].length() - 1).split(", ");
            BigInteger n = integer(args[0]);
            String expected = columns[1];
            switch (name) {
                case "factor_from" -> factors(expected, Sequences.factor(n.longValue()), name);
                case "factor_u128_from" -> {
                    Sequences.Factorization got = Sequences.factorU128(n, integer(args[1]).longValue());
                    Matcher rest = Pattern.compile("rest: (\\d+)").matcher(expected);
                    Check.isTrue(rest.find(), "reference remainder");
                    Check.equal(new BigInteger(rest.group(1)), got.rest(), name + " remainder");
                    factors(expected, got.factors(), name);
                }
                case "is_prime_u128" -> Check.equal(expected,
                        switch (Sequences.isPrimeU128(n)) {
                            case COMPOSITE -> "Composite";
                            case PRIME -> "Prime";
                            case PROBABLE_PRIME -> "ProbablePrime";
                        }, name);
                case "radical" -> Check.equal(expected,
                        "Ok(" + Long.toUnsignedString(Sequences.radical(n.longValue())) + ")", name);
                case "abc_quality" -> Check.equal(Double.valueOf(expected.substring(3,
                        expected.length() - 1)), Sequences.abcQuality(n.longValue(),
                                integer(args[1]).longValue(), integer(args[2]).longValue()), name);
                case "prime_count_pin" -> Check.equal(expected,
                        "Ok(" + Sequences.primeCount(n.longValue()) + ")", name);
                case "prime_count_work_len" -> Check.equal(expected,
                        Long.toString(Sequences.primeCountWorkLen(n.longValue())), name);
                default -> throw new AssertionError(name);
            }
            rows++;
        }
        Check.equal(12, rows, "plain factor and prime rows replayed");
        int counts = 0;
        for (String line : Files.readAllLines(Path.of("tests/generated/named_numbers.tsv"))) {
            if (!line.startsWith("prime_count")) {
                continue;
            }
            String[] c = line.split("\t");
            long n = Long.parseUnsignedLong(c[1]);
            long got = c[0].equals("prime_count") ? Sequences.primeCount(n)
                    : Sequences.primeCountWorkLen(n);
            Check.equal(c[2], Long.toUnsignedString(got), c[0] + "(" + c[1] + ")");
            counts++;
        }
        Check.equal(31, counts, "named prime rows replayed");

        // Given boundary inputs, when the wrappers run, then domains and result shapes are preserved.
        Check.equal(List.of(), Sequences.factor(1), "one has no factors");
        Sequences.Factorization one = Sequences.factorU128(BigInteger.ONE, 0);
        Check.equal(List.of(), one.factors(), "wide one has no factors");
        Check.equal(BigInteger.ONE, one.rest(), "wide one is complete");
        BigInteger power = BigInteger.ONE.shiftLeft(127);
        Sequences.Factorization wide = Sequences.factorU128(power, 0);
        Check.equal(List.of(new Sequences.PrimeFactor(BigInteger.TWO, 127)), wide.factors(),
                "wide power factors");
        Check.equal(BigInteger.ONE, wide.rest(), "wide power is complete");
        Check.equal(Sequences.PrimeTest.PRIME, Sequences.isPrimeU128(BigInteger.TWO), "exact prime");
        Check.equal(Sequences.PrimeTest.COMPOSITE, Sequences.isPrimeU128(BigInteger.ZERO), "zero");
        Check.equal(Sequences.PrimeTest.COMPOSITE,
                Sequences.isPrimeU128(BigInteger.ONE.shiftLeft(128).subtract(BigInteger.ONE)),
                "unsigned maximum");
        invalid(() -> Sequences.factor(0), "zero factor");
        invalid(() -> Sequences.factorU128(BigInteger.ZERO, 0), "zero wide factor");
        invalid(() -> Sequences.factorU128(power.shiftLeft(1), 0), "wide factor range");
        invalid(() -> Sequences.isPrimeU128(BigInteger.ONE.negate()), "negative prime input");
        invalid(() -> Sequences.isPrimeU128(power.shiftLeft(1)), "wide prime range");
        invalid(() -> Sequences.radical(0), "zero radical");
        invalid(() -> Sequences.abcQuality(2, 2, 4), "non-coprime abc");
        invalid(() -> Sequences.primeCount(100, 0), "short work buffer");
        Check.equal(2L * (1L << 32), Sequences.primeCountWorkLen(-1L), "maximum work length");
        try {
            Sequences.primeCount(100, -1);
            Check.fail("negative work length accepted");
        } catch (IllegalArgumentException expected) {
            // Native allocation must not receive a negative capacity.
        }
    }
}
