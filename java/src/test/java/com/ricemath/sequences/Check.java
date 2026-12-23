package com.ricemath.sequences;

/** A small check helper for the plain test programs. */
final class Check {
    private static int failures;

    private Check() {
    }

    static synchronized void fail(String message) {
        failures++;
        System.out.println("FAIL: " + message);
    }

    static void equal(Object want, Object got, String what) {
        if (!want.equals(got)) {
            fail(what + ": want " + want + ", got " + got);
        }
    }

    static void isTrue(boolean ok, String what) {
        if (!ok) {
            fail(what);
        }
    }

    /** Prints the result and exits with 1 when a check failed. */
    static void finish(String name, int count) {
        if (failures > 0) {
            System.out.println(name + ": " + failures + " failures");
            System.exit(1);
        }
        System.out.println(name + ": ok, " + count + " checks");
    }
}
