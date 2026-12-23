package com.ricemath.sequences;

import java.io.IOException;
import java.math.BigInteger;
import java.nio.file.Path;
import java.util.List;
import java.util.Map;

/**
 * Checks the error path: kinds, fields, no process stop, and the loader message. Run: ErrorTest
 * runs the checks; ErrorTest probe is the child program of the loader check.
 */
public final class ErrorTest {
    private ErrorTest() {
    }

    private static SequencesException catchIt(Runnable r) {
        try {
            r.run();
        } catch (SequencesException e) {
            return e;
        }
        Check.fail("no exception");
        return null;
    }

    /** Runs the checks. */
    public static void main(String[] args) throws IOException, InterruptedException {
        if (args.length > 0 && args[0].equals("probe")) {
            try {
                Sequences.totient(6);
            } catch (SequencesException e) {
                System.out.println(e.kind() + " " + e.getMessage());
            }
            return;
        }
        SequencesException e = catchIt(() -> Sequences.totient(0));
        Check.equal(ErrorKind.INVALID_INPUT, e.kind(), "totient(0) kind");
        Check.equal("n", e.field(), "totient(0) field");
        Check.equal(1, e.position(), "totient(0) position");
        Check.isTrue(!e.reason().isEmpty(), "reason text");
        e = catchIt(() -> Sequences.factorial(40));
        Check.equal(ErrorKind.OVERFLOW, e.kind(), "factorial(40) kind");
        e = catchIt(() -> Sequences.berlekampMassey(new long[] {1, 2, 3, 4}, 97, 3, 10));
        Check.equal("out", e.field(), "buffer field");
        e = catchIt(() -> Sequences.binomialTransform(
                new BigInteger[] {BigInteger.ONE.shiftLeft(127)}));
        Check.equal(ErrorKind.INVALID_INPUT, e.kind(), "128-bit range");
        e = catchIt(() -> Sequences.fibonacciIndex(BigInteger.valueOf(-1)));
        Check.equal(ErrorKind.INVALID_INPUT, e.kind(), "negative u128");
        // The process is still alive and the library still works after errors.
        Check.equal(2L, Sequences.totient(6), "totient(6) after errors");
        Check.isTrue(!Sequences.version().isEmpty(), "version text");

        String java = Path.of(System.getProperty("java.home"), "bin", "java").toString();
        ProcessBuilder pb = new ProcessBuilder(List.of(java, "--enable-native-access=ALL-UNNAMED",
                "-Dricemath.sequences.lib=/nonexistent/none.so", "-Dricemath.sequences.platform=plan9-riscv",
                "-cp", System.getProperty("java.class.path"), "com.ricemath.sequences.ErrorTest",
                "probe"));
        Map<String, String> env = pb.environment();
        env.remove("RICEMATH_SEQUENCES_LIB");
        env.remove("LD_LIBRARY_PATH");
        pb.redirectErrorStream(true);
        Process p = pb.start();
        String out = new String(p.getInputStream().readAllBytes());
        p.waitFor();
        Check.isTrue(out.contains("LIBRARY_UNAVAILABLE"), "loader kind: " + out);
        Check.isTrue(out.contains("ricemath.sequences.lib"), "loader names the property: " + out);
        Check.isTrue(out.contains("ricemath_sequences_capi"), "loader names the file: " + out);
        pb = new ProcessBuilder(List.of(java, "--enable-native-access=ALL-UNNAMED",
                "-Dricemath.sequences.platform=plan9-riscv",
                "-cp", System.getProperty("java.class.path"), "com.ricemath.sequences.ErrorTest",
                "probe"));
        pb.environment().remove("RICEMATH_SEQUENCES_LIB");
        pb.redirectErrorStream(true);
        p = pb.start();
        out = new String(p.getInputStream().readAllBytes());
        p.waitFor();
        Check.isTrue(out.contains("plan9-riscv"), "loader names the platform: " + out);
        Check.isTrue(out.contains("ricemath.sequences.lib"), "platform error names the property: " + out);
        Check.finish("ErrorTest", 14);
    }
}
