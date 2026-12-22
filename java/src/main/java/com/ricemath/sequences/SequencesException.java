package com.ricemath.sequences;

import java.util.OptionalDouble;
import java.util.OptionalLong;

/** The one error type of the library. It holds the error kind and the fields of the C error detail. */
public final class SequencesException extends RuntimeException {
    private static final long serialVersionUID = 1L;

    private final ErrorKind kind;
    private final int position;
    private final String field;
    private final String reason;
    private final boolean hasExpected;
    private final boolean hasFound;
    private final boolean hasIndex;
    private final boolean hasExpectedValue;
    private final boolean hasFoundValue;
    private final long expected;
    private final long found;
    private final long index;
    private final double expectedValue;
    private final double foundValue;

    SequencesException(ErrorKind kind, int position, int set, long[] numbers, double[] values,
            String field, String reason) {
        super(kind + (position > 0 ? " at parameter " + position : "")
                + (field.isEmpty() ? "" : " (" + field + ")") + ": " + reason);
        this.kind = kind;
        this.position = position;
        this.field = field;
        this.reason = reason;
        this.hasExpected = (set & 1) != 0;
        this.hasFound = (set & 2) != 0;
        this.hasIndex = (set & 4) != 0;
        this.hasExpectedValue = (set & 8) != 0;
        this.hasFoundValue = (set & 16) != 0;
        this.expected = numbers[0];
        this.found = numbers[1];
        this.index = numbers[2];
        this.expectedValue = values[0];
        this.foundValue = values[1];
    }

    SequencesException(ErrorKind kind, String field, String reason) {
        this(kind, 0, 0, new long[3], new double[2], field, reason);
    }

    /** Returns the error kind. */
    public ErrorKind kind() {
        return kind;
    }

    /** Returns the one-based position of the bad parameter, or 0 when the error names none. */
    public int position() {
        return position;
    }

    /** Returns the name of the field that the error is about; it may be empty. */
    public String field() {
        return field;
    }

    /** Returns the reason text of the error. */
    public String reason() {
        return reason;
    }

    /** Returns the expected count (unsigned) when the library gave one. */
    public OptionalLong expected() {
        return hasExpected ? OptionalLong.of(expected) : OptionalLong.empty();
    }

    /** Returns the found count (unsigned) when the library gave one. */
    public OptionalLong found() {
        return hasFound ? OptionalLong.of(found) : OptionalLong.empty();
    }

    /** Returns the index (unsigned) when the library gave one. */
    public OptionalLong index() {
        return hasIndex ? OptionalLong.of(index) : OptionalLong.empty();
    }

    /** Returns the expected value when the library gave one. */
    public OptionalDouble expectedValue() {
        return hasExpectedValue ? OptionalDouble.of(expectedValue) : OptionalDouble.empty();
    }

    /** Returns the found value when the library gave one. */
    public OptionalDouble foundValue() {
        return hasFoundValue ? OptionalDouble.of(foundValue) : OptionalDouble.empty();
    }
}
