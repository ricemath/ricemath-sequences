package com.ricemath.sequences;

import java.math.BigInteger;

/**
 * An exact fraction in lowest terms.
 *
 * @param numerator the numerator, with the sign
 * @param denominator the denominator, positive
 */
public record Fraction(BigInteger numerator, BigInteger denominator) {
}
