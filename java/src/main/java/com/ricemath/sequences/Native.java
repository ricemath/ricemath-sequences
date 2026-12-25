package com.ricemath.sequences;

import java.io.IOException;
import java.io.InputStream;
import java.lang.foreign.Arena;
import java.lang.foreign.FunctionDescriptor;
import java.lang.foreign.Linker;
import java.lang.foreign.MemoryLayout;
import java.lang.foreign.MemorySegment;
import java.lang.foreign.SymbolLookup;
import java.lang.foreign.ValueLayout;
import java.lang.invoke.MethodHandle;
import java.math.BigInteger;
import java.nio.ByteOrder;
import java.nio.file.Files;
import java.nio.file.Path;
import java.nio.file.StandardCopyOption;
import java.util.ArrayList;
import java.util.List;
import java.util.Locale;
import java.util.Map;
import java.util.concurrent.ConcurrentHashMap;

/** The loader and the call path to the C library. */
@SuppressWarnings("restricted")
final class Native {
    static final String PROPERTY = "ricemath.sequences.lib";
    static final String ENVIRONMENT = "RICEMATH_SEQUENCES_LIB";

    private static final int DETAIL_SIZE = 208;
    private static final MemoryLayout U128 = MemoryLayout.structLayout(
            ValueLayout.JAVA_LONG, ValueLayout.JAVA_LONG);
    private static final boolean BIG = ByteOrder.nativeOrder() == ByteOrder.BIG_ENDIAN;
    private static final BigInteger TWO64 = BigInteger.ONE.shiftLeft(64);
    private static final Linker LINKER = Linker.nativeLinker();
    private static final Map<String, MethodHandle> HANDLES = new ConcurrentHashMap<>();
    private static SymbolLookup lookup;

    private Native() {
    }

    /** Returns the file name of the C library on this system. */
    static String fileName() {
        String os = System.getProperty("os.name", "").toLowerCase(Locale.ROOT);
        if (os.contains("win")) {
            return "ricemath_sequences_capi.dll";
        }
        if (os.contains("mac")) {
            return "libricemath_sequences_capi.dylib";
        }
        return "libricemath_sequences_capi.so";
    }

    /** Returns the platform name, os and architecture, for example linux-x86_64. */
    static String platform() {
        String forced = System.getProperty("ricemath.sequences.platform");
        if (forced != null && !forced.isEmpty()) {
            return forced;
        }
        String os = System.getProperty("os.name", "").toLowerCase(Locale.ROOT);
        String arch = System.getProperty("os.arch", "").toLowerCase(Locale.ROOT);
        String osName = os.contains("win") ? "windows" : os.contains("mac") ? "macos" : "linux";
        boolean arm = arch.equals("aarch64") || arch.equals("arm64");
        boolean intel = arch.equals("amd64") || arch.equals("x86_64");
        return osName + "-" + (arm ? "aarch64" : intel ? "x86_64" : arch);
    }

    /** Writes the library to a private temporary folder that is removed at the end. */
    private static Path extract(InputStream in, String name) throws IOException {
        Path dir = Files.createTempDirectory("ricemath-sequences");
        Path file = dir.resolve(name);
        Files.copy(in, file, StandardCopyOption.REPLACE_EXISTING);
        Runtime.getRuntime().addShutdownHook(new Thread(() -> {
            try {
                Files.deleteIfExists(file);
                Files.deleteIfExists(dir);
            } catch (IOException e) {
                file.toFile().deleteOnExit();
                dir.toFile().deleteOnExit();
            }
        }));
        return file;
    }

    private static SymbolLookup find() {
        String name = fileName();
        String path = System.getProperty(PROPERTY);
        if (path == null || path.isEmpty()) {
            path = System.getenv(ENVIRONMENT);
        }
        List<String> tried = new ArrayList<>();
        if (path != null && !path.isEmpty()) {
            try {
                return SymbolLookup.libraryLookup(Path.of(path), Arena.global());
            } catch (RuntimeException e) {
                tried.add(path + " (" + e.getMessage() + ")");
            }
        }
        String platform = platform();
        try (InputStream in = Native.class.getResourceAsStream("/native/" + platform + "/" + name)) {
            if (in != null) {
                return SymbolLookup.libraryLookup(extract(in, name), Arena.global());
            }
            tried.add("the jar (no native/" + platform + "/" + name + " for the platform "
                    + platform + ")");
        } catch (IOException | RuntimeException e) {
            tried.add("the jar (" + e.getMessage() + ")");
        }
        try {
            return SymbolLookup.libraryLookup(name, Arena.global());
        } catch (RuntimeException e) {
            tried.add("the system library path (" + e.getMessage() + ")");
        }
        throw new SequencesException(ErrorKind.LIBRARY_UNAVAILABLE, PROPERTY,
                "cannot load " + name + "; set the system property " + PROPERTY
                + " or the environment variable " + ENVIRONMENT + " to the file " + name
                + "; tried " + String.join(", ", tried));
    }

    private static synchronized SymbolLookup symbols() {
        if (lookup == null) {
            lookup = find();
        }
        return lookup;
    }

    private static MethodHandle handle(String fn, String sig, boolean detail, char ret) {
        return HANDLES.computeIfAbsent(fn, key -> {
            List<MemoryLayout> args = new ArrayList<>();
            for (char c : sig.toCharArray()) {
                args.add(switch (c) {
                    case 'J' -> ValueLayout.JAVA_LONG;
                    case 'I' -> ValueLayout.JAVA_INT;
                    case 'Q' -> U128;
                    default -> ValueLayout.ADDRESS;
                });
            }
            if (detail) {
                args.add(ValueLayout.ADDRESS);
            }
            MemoryLayout[] array = args.toArray(new MemoryLayout[0]);
            FunctionDescriptor d = ret == 'P'
                    ? FunctionDescriptor.of(ValueLayout.ADDRESS, array)
                    : FunctionDescriptor.of(ValueLayout.JAVA_INT, array);
            MemorySegment address = symbols().find(fn).orElseThrow(() ->
                    new SequencesException(ErrorKind.LIBRARY_UNAVAILABLE, fn,
                            "the library has no symbol " + fn));
            return LINKER.downcallHandle(address, d);
        });
    }

    private static Object invoke(MethodHandle h, List<Object> args) {
        try {
            return h.invokeWithArguments(args);
        } catch (RuntimeException | Error e) {
            throw e;
        } catch (Throwable t) {
            throw new IllegalStateException(t);
        }
    }

    /**
     * Calls a function that ends with the error detail. The signature has one letter for each
     * argument before the detail: J (64 bit), I (32 bit), Q (128 bit value), P (pointer).
     */
    static void call(Arena arena, String fn, String sig, Object... args) {
        MemorySegment detail = arena.allocate(DETAIL_SIZE, 8);
        List<Object> list = new ArrayList<>(List.of(args));
        list.add(detail);
        int code = (Integer) invoke(handle(fn, sig, true, 'I'), list);
        if (code != 0) {
            throw error(arena, code, detail);
        }
    }

    private static SequencesException error(Arena arena, int code, MemorySegment d) {
        int kind = (Integer) invoke(handle("rm_sequences_error_kind", "I", false, 'I'),
                List.of(code));
        return new SequencesException(ErrorKind.fromNative(kind), code >>> 8,
                d.get(ValueLayout.JAVA_INT, 4),
                new long[] {d.get(ValueLayout.JAVA_LONG, 8), d.get(ValueLayout.JAVA_LONG, 16),
                    d.get(ValueLayout.JAVA_LONG, 24)},
                new double[] {d.get(ValueLayout.JAVA_DOUBLE, 32),
                    d.get(ValueLayout.JAVA_DOUBLE, 40)},
                d.getString(48), d.getString(80));
    }

    /** Returns the version text of the core crate. */
    static String version() {
        MemorySegment s = (MemorySegment) invoke(handle("rm_sequences_version", "", false, 'P'),
                List.of());
        return s.reinterpret(256).getString(0);
    }

    // 128-bit helpers: a 128-bit integer is two 64-bit words in native order.

    static void put128(MemorySegment seg, long offset, BigInteger v, boolean signed, String field) {
        boolean fits = signed ? v.bitLength() <= 127 : v.signum() >= 0 && v.bitLength() <= 128;
        if (!fits) {
            throw new SequencesException(ErrorKind.INVALID_INPUT, field,
                    "the value does not fit " + (signed ? "a signed" : "an unsigned")
                    + " 128-bit integer");
        }
        long lo = v.longValue();
        long hi = v.shiftRight(64).longValue();
        seg.set(ValueLayout.JAVA_LONG, offset, BIG ? hi : lo);
        seg.set(ValueLayout.JAVA_LONG, offset + 8, BIG ? lo : hi);
    }

    static BigInteger get128(MemorySegment seg, long offset) {
        long a = seg.get(ValueLayout.JAVA_LONG, offset);
        long b = seg.get(ValueLayout.JAVA_LONG, offset + 8);
        long lo = BIG ? b : a;
        long hi = BIG ? a : b;
        BigInteger unsigned = new BigInteger(Long.toUnsignedString(lo));
        return BigInteger.valueOf(hi).multiply(TWO64).add(unsigned);
    }

    /** Reads an unsigned 128-bit integer. */
    static BigInteger getU128(MemorySegment seg, long offset) {
        BigInteger v = get128(seg, offset);
        return v.signum() < 0 ? v.add(TWO64.shiftLeft(64)) : v;
    }

    static MemorySegment array128(Arena arena, BigInteger[] values, String field) {
        MemorySegment seg = arena.allocate(Math.max(16L, 16L * values.length), 16);
        for (int i = 0; i < values.length; i++) {
            put128(seg, 16L * i, values[i], true, field);
        }
        return seg;
    }

    static MemorySegment buffer128(Arena arena, long length) {
        return arena.allocate(Math.max(16L, Math.multiplyExact(16L, length)), 16);
    }

    static MemorySegment array64(Arena arena, long[] values) {
        MemorySegment seg = arena.allocate(Math.max(16L, 8L * values.length), 16);
        MemorySegment.copy(values, 0, seg, ValueLayout.JAVA_LONG, 0, values.length);
        return seg;
    }

    static MemorySegment buffer64(Arena arena, long length) {
        return arena.allocate(Math.max(16L, Math.multiplyExact(8L, length)), 16);
    }

    static MemorySegment u128Value(Arena arena, BigInteger v) {
        MemorySegment seg = arena.allocate(16, 16);
        put128(seg, 0, v, false, "x");
        return seg;
    }
}
