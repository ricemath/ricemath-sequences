package com.ricemath.sequences;

/** The kind of an error. The C library codes never reach the caller as numbers. */
public enum ErrorKind {
    /** An argument was rejected. */
    INVALID_INPUT,
    /** The exact answer does not fit the result type. */
    OVERFLOW,
    /** The input has no value. */
    NO_VALUE,
    /** The C library found a null pointer. */
    NULL_POINTER,
    /** The C library stopped on an internal panic. */
    PANIC,
    /** The C library gave a kind that this binding does not know. */
    UNKNOWN_ERROR,
    /** The C library file could not be loaded. */
    LIBRARY_UNAVAILABLE;

    static ErrorKind fromNative(int kind) {
        return switch (kind) {
            case 1 -> INVALID_INPUT;
            case 2 -> OVERFLOW;
            case 3 -> NO_VALUE;
            case 4 -> NULL_POINTER;
            case 5 -> PANIC;
            default -> UNKNOWN_ERROR;
        };
    }
}
