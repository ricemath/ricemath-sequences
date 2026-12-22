package com.ricemath.sequences;

import java.math.BigInteger;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.List;
import java.util.concurrent.ExecutorService;
import java.util.concurrent.Executors;
import java.util.concurrent.Future;

/** Calls the library from 4 threads at once; each result must equal the single-thread result. */
public final class ThreadTest {
    private ThreadTest() {
    }

    private static String sample(int i) {
        long[] primes = new long[20];
        Sequences.primesInto(primes);
        BigInteger[] a = {BigInteger.ONE, BigInteger.TWO, BigInteger.valueOf(i)};
        return Sequences.binomial(40, i % 20) + " " + Sequences.fibonacci(i % 90) + " "
                + Arrays.toString(primes) + " " + Sequences.isPrime(1_000_003L + i)
                + " " + Arrays.toString(Sequences.binomialTransform(a));
    }

    /** Runs the check. */
    public static void main(String[] args) throws Exception {
        int rounds = 300;
        String[] want = new String[rounds];
        for (int i = 0; i < rounds; i++) {
            want[i] = sample(i);
        }
        ExecutorService pool = Executors.newFixedThreadPool(4);
        List<Future<Integer>> jobs = new ArrayList<>();
        for (int t = 0; t < 4; t++) {
            jobs.add(pool.submit(() -> {
                int bad = 0;
                for (int i = 0; i < rounds; i++) {
                    if (!want[i].equals(sample(i))) {
                        bad++;
                    }
                }
                return bad;
            }));
        }
        for (Future<Integer> f : jobs) {
            Check.equal(0, f.get(), "thread mismatches");
        }
        pool.shutdown();
        Check.finish("ThreadTest", 4 * rounds);
    }
}
