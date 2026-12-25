package com.ricemath.sequences;

import java.io.IOException;
import java.lang.reflect.Method;
import java.lang.reflect.Modifier;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.HashSet;
import java.util.List;
import java.util.Set;
import java.util.regex.Matcher;
import java.util.regex.Pattern;

/**
 * Lists the functions of the C header. Each one needs a Java method or an entry in the exception
 * list, and each entry needs a reason in java/README.md. Run: CoverageTest [header] [readme].
 */
public final class CoverageTest {
    /** Functions with no Java method. The reason of each is in java/README.md. */
    private static final Set<String> EXCEPTIONS = Set.of(
            "error_kind", "error_kind_name",
            "motzkin",
            "motzkin_u128",
            "schroeder_large",
            "schroeder_large_u128",
            "schroeder_small",
            "schroeder_small_u128",
            "zigzag",
            "zigzag_u128",
            "zigzag_work_len",
            "bernoulli",
            "genocchi",
            "prime_count",
            "prime_count_work_len");

    private CoverageTest() {
    }

    static String camel(String snake) {
        StringBuilder b = new StringBuilder();
        boolean up = false;
        for (char c : snake.toCharArray()) {
            if (c == '_') {
                up = true;
            } else {
                b.append(up ? Character.toUpperCase(c) : c);
                up = false;
            }
        }
        return b.toString();
    }

    /** Runs the coverage check. */
    public static void main(String[] args) throws IOException {
        Path header = Path.of(args.length > 0 ? args[0] : "capi/include/ricemath_sequences.h");
        Path readme = Path.of(args.length > 1 ? args[1] : "java/README.md");
        Matcher m = Pattern.compile("(?m)^[^#\\n]* rm_sequences_([a-z0-9_]+)\\(")
                .matcher(Files.readString(header));
        List<String> names = new ArrayList<>();
        while (m.find()) {
            names.add(m.group(1));
        }
        Check.isTrue(names.size() >= 40, "the header lists " + names.size() + " functions");
        Set<String> methods = new HashSet<>();
        for (Method method : Sequences.class.getDeclaredMethods()) {
            if (Modifier.isPublic(method.getModifiers())) {
                methods.add(method.getName());
            }
        }
        String page = Files.readString(readme);
        for (String name : names) {
            if (EXCEPTIONS.contains(name)) {
                Check.isTrue(page.contains("`" + name + "`"), name + " has no reason in README.md");
            } else {
                Check.isTrue(methods.contains(camel(name)), name + " has no Java method");
                Check.isTrue(page.contains("`" + camel(name) + "`"),
                        camel(name) + " is not in README.md");
            }
        }
        for (String e : EXCEPTIONS) {
            Check.isTrue(names.contains(e), e + " is in the exception list but not in the header");
        }
        Check.finish("CoverageTest", names.size());
    }
}
