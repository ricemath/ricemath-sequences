package com.ricemath.sequences;

import java.math.BigInteger;
import java.util.Arrays;

/** The example of java/README.md. */
public final class Example {
    private Example() {
    }

    /**
     * Runs the example.
     *
     * @param args not used
     */
    public static void main(String[] args) {
        System.out.println("Ways to pick 5 of 12: " + Sequences.binomial(12, 5));
        System.out.println("The 50th Fibonacci number: " + Sequences.fibonacci(50));
        System.out.println("Is 1000003 prime? " + Sequences.isPrime(1_000_003L));
        long[] primes = new long[8];
        Sequences.primesInto(primes);
        System.out.println("First primes: " + Arrays.toString(primes));
        BigInteger[] ones = {BigInteger.ONE, BigInteger.ONE, BigInteger.ONE, BigInteger.ONE};
        System.out.println("Binomial transform: " + Arrays.toString(Sequences.binomialTransform(ones)));
        try {
            Sequences.factorial(40);
        } catch (SequencesException e) {
            System.out.println("Error kind: " + e.kind());
            System.out.println("Message: " + e.getMessage());
        }
    }
}
