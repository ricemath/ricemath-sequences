package com.ricemath.sequences;

import java.io.IOException;
import java.math.BigInteger;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.List;

/**
 * Replays the reference file of the named numbers (default tests/generated/named_numbers.tsv).
 * Every result is an exact integer, so there is no tolerance. A value that does not fit the output
 * type must give an overflow error. Run: NamedTest [table].
 */
public final class NamedTest {
    private static final BigInteger U64 = BigInteger.ONE.shiftLeft(64).subtract(BigInteger.ONE);
    private static final BigInteger U128 = BigInteger.ONE.shiftLeft(128).subtract(BigInteger.ONE);
    private static int rows;

    private NamedTest() {
    }

    private interface Call {
        Object run(int n);
    }

    private static boolean overflows(Call c, int n) {
        try {
            c.run(n);
            return false;
        } catch (SequencesException e) {
            Check.isTrue(e.kind() == ErrorKind.OVERFLOW, "kind at " + n + ": " + e.kind());
            return true;
        }
    }

    private static void unsigned(String name, int n, BigInteger want, Call narrow, Call wide) {
        Check.isTrue(overflows(wide, n) == (want.compareTo(U128) > 0), name + " wide overflow at " + n);
        if (want.compareTo(U128) <= 0) {
            Check.isTrue(want.equals(wide.run(n)), name + "U128(" + n + ")");
        }
        if (want.compareTo(U64) <= 0) {
            long got = (Long) narrow.run(n);
            Check.isTrue(want.equals(new BigInteger(Long.toUnsignedString(got))), name + "(" + n + ")");
        } else {
            Check.isTrue(overflows(narrow, n), name + " narrow overflow at " + n);
        }
        rows++;
    }

    /**
     * Runs the replay.
     *
     * @param args the optional path of the reference file
     * @throws IOException when the file cannot be read
     */
    public static void main(String[] args) throws IOException {
        Path table = Path.of(args.length > 0 ? args[0] : "tests/generated/named_numbers.tsv");
        List<String> lines = Files.readAllLines(table);
        for (String line : lines) {
            if (line.startsWith("#") || line.startsWith("function\t")) {
                continue;
            }
            String[] c = line.split("\t");
            if (c[0].startsWith("prime_count") || c[0].equals("zigzag_work_len")) {
                continue;
            }
            int n = Integer.parseInt(c[1]);
            switch (c[0]) {
                case "motzkin" -> unsigned("motzkin", n, new BigInteger(c[2]),
                        i -> Sequences.motzkin(i), i -> Sequences.motzkinU128(i));
                case "schroeder_large" -> unsigned("schroederLarge", n, new BigInteger(c[2]),
                        i -> Sequences.schroederLarge(i), i -> Sequences.schroederLargeU128(i));
                case "schroeder_small" -> unsigned("schroederSmall", n, new BigInteger(c[2]),
                        i -> Sequences.schroederSmall(i), i -> Sequences.schroederSmallU128(i));
                case "zigzag" -> unsigned("zigzag", n, new BigInteger(c[2]),
                        i -> Sequences.zigzag(i), i -> Sequences.zigzagU128(i));
                case "genocchi" -> {
                    BigInteger want = new BigInteger(c[2]);
                    if (overflows(i -> Sequences.genocchi(i), n)) {
                        // The functions are exact to n = 38 (docs/expansion/named-numbers-and-prime-count.md).
                        Check.isTrue(n > 38, "genocchi overflow at " + n);
                    } else {
                        Check.isTrue(want.equals(Sequences.genocchi(n)), "genocchi(" + n + ")");
                    }
                    rows++;
                }
                case "bernoulli" -> {
                    String[] f = c[2].split("/");
                    if (overflows(i -> Sequences.bernoulli(i), n)) {
                        Check.isTrue(n > 38, "bernoulli overflow at " + n);
                    } else {
                        Fraction got = Sequences.bernoulli(n);
                        Check.isTrue(got.numerator().equals(new BigInteger(f[0]))
                                && got.denominator().equals(new BigInteger(f[1])), "bernoulli(" + n + ")");
                    }
                    rows++;
                }
                default -> { }
            }
        }
        Check.isTrue(rows > 700, "rows replayed: " + rows);
        // Given an index above the limit, when a function runs, then the caller gets OVERFLOW.
        Check.isTrue(overflows(i -> Sequences.zigzag(i), -1), "zigzag at the unsigned maximum");
        Check.isTrue(overflows(i -> Sequences.bernoulli(i), 64), "bernoulli(64)");
        Check.isTrue(Sequences.zigzagWorkLen(3) == 8, "zigzagWorkLen");
        Check.isTrue(Sequences.bernoulli(1).numerator().equals(BigInteger.ONE.negate()), "B(1)");
        Check.finish("NamedTest", rows);
    }
}
