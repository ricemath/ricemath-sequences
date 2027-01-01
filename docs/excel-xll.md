# Excel XLL add-in

## Install

The XLL is a native add-in for 64-bit Excel for Windows only. It is not signed and not
published. It exposes sequence functions and library metadata in the `SEQUENCES` namespace, over the
C library in [c-api.md](https://github.com/ricemath/ricemath-sequences/blob/main/docs/c-api.md).

The page with every function, with plain words and an example for each, is [the Excel page](https://github.com/ricemath/ricemath-sequences/blob/main/docs/excel.md). This page keeps the install and technical text of the XLL.

## Which route

- The [Office.js add-in](https://github.com/ricemath/ricemath-sequences/blob/main/docs/excel.md) works where Office.js exists: Excel on the web, on Mac and on Windows.
- The XLL works in Windows desktop Excel only. It needs no web server and runs the functions through the native C library.

Both routes use the same names `SEQUENCES.<ID>`. Load only one of them in a workbook.

## Functions

Enter formulas as `=SEQUENCES.FIBONACCI(10)`. Every argument and result is dimensionless:
an index, a count, a term, a coefficient, a residue or a buffer length in cells.
Excel passes each number as a double (IEEE 754 binary64). A scalar result is a number;
an array result fills a row. The C function in the table receives the numeric arguments and bounded local scratch storage when needed. `VERSION` returns text.
The enum numbers of the C status values are 0 `RM_SEQUENCES_OK`, 1 `RM_SEQUENCES_INVALID_INPUT`,
2 `RM_SEQUENCES_OVERFLOW`, 3 `RM_SEQUENCES_NO_VALUE`, 4 `RM_SEQUENCES_NULL_POINTER`,
5 `RM_SEQUENCES_PANIC` and 6 `RM_SEQUENCES_UNKNOWN_ERROR`.

| Excel name | Arguments (all dimensionless) | C function | Result |
| --- | --- | --- | --- |
| `SEQUENCES.TOTIENT` | n | `rm_sequences_totient` | integer count |
| `SEQUENCES.MOBIUS` | n | `rm_sequences_mobius` | -1, 0 or 1 |
| `SEQUENCES.DIVISOR_COUNT` | n | `rm_sequences_divisor_count` | integer count |
| `SEQUENCES.DIVISOR_SIGMA` | k, n | `rm_sequences_divisor_sigma` | integer sum |
| `SEQUENCES.OMEGA` | n | `rm_sequences_omega` | integer count |
| `SEQUENCES.BIG_OMEGA` | n | `rm_sequences_big_omega` | integer count |
| `SEQUENCES.BERLEKAMP_MASSEY` | seq, p, out, work | `rm_sequences_berlekamp_massey` | row of coefficients |
| `SEQUENCES.BINOMIAL` | n, k | `rm_sequences_binomial` | integer count |
| `SEQUENCES.CATALAN` | n | `rm_sequences_catalan` | integer count |
| `SEQUENCES.BELL` | n | `rm_sequences_bell` | integer count |
| `SEQUENCES.MOTZKIN` | n | `rm_sequences_motzkin` | integer count |
| `SEQUENCES.SCHROEDER_LARGE` | n | `rm_sequences_schroeder_large` | integer count |
| `SEQUENCES.SCHROEDER_SMALL` | n | `rm_sequences_schroeder_small` | integer count |
| `SEQUENCES.STIRLING2` | n, k | `rm_sequences_stirling2` | integer count |
| `SEQUENCES.STIRLING1` | n, k | `rm_sequences_stirling1` | integer count |
| `SEQUENCES.FACTORIAL` | n | `rm_sequences_factorial` | integer |
| `SEQUENCES.DOUBLE_FACTORIAL` | n | `rm_sequences_double_factorial` | integer |
| `SEQUENCES.SUBFACTORIAL` | n | `rm_sequences_subfactorial` | integer count |
| `SEQUENCES.POLYGONAL` | s, n | `rm_sequences_polygonal` | integer |
| `SEQUENCES.PYRAMIDAL` | s, n | `rm_sequences_pyramidal` | integer |
| `SEQUENCES.POLYGONAL_INDEX` | s, x | `rm_sequences_polygonal_index` | integer index |
| `SEQUENCES.EULER_TRANSFORM` | a, out, work | `rm_sequences_euler_transform` | row of integers |
| `SEQUENCES.INVERSE_EULER_TRANSFORM` | b, out, work | `rm_sequences_inverse_euler_transform` | row of integers |
| `SEQUENCES.FIBONACCI` | n | `rm_sequences_fibonacci` | integer |
| `SEQUENCES.LUCAS` | n | `rm_sequences_lucas` | integer |
| `SEQUENCES.FIBONACCI_INTO` | out | `rm_sequences_fibonacci_into` | row of integers |
| `SEQUENCES.FIBONACCI_INDEX` | x | `rm_sequences_fibonacci_index` | integer index |
| `SEQUENCES.GUESS_LINEAR_RECURRENCE` | seq, out, work | `rm_sequences_guess_linear_recurrence` | row of coefficients |
| `SEQUENCES.LINEAR_RECURRENCE_NTH` | coeffs, init, n, work | `rm_sequences_linear_recurrence_nth` | integer |
| `SEQUENCES.LINEAR_RECURRENCE_NTH_MOD` | coeffs, init, n, p, work | `rm_sequences_linear_recurrence_nth_mod` | integer below p |
| `SEQUENCES.PARTITIONS_INTO` | out | `rm_sequences_partitions_into` | row of integers |
| `SEQUENCES.DISTINCT_PARTITIONS_INTO` | out | `rm_sequences_distinct_partitions_into` | row of integers |
| `SEQUENCES.IS_PRIME` | n | `rm_sequences_is_prime` | 0 or 1 |
| `SEQUENCES.NEXT_PRIME` | n | `rm_sequences_next_prime` | integer |
| `SEQUENCES.PREV_PRIME` | n | `rm_sequences_prev_prime` | integer |
| `SEQUENCES.PRIMES_INTO` | out | `rm_sequences_primes_into` | row of integers |
| `SEQUENCES.NTH_PRIME` | n | `rm_sequences_nth_prime` | integer |
| `SEQUENCES.BINOMIAL_TRANSFORM` | a, out | `rm_sequences_binomial_transform` | row of integers |
| `SEQUENCES.INVERSE_BINOMIAL_TRANSFORM` | a, out | `rm_sequences_inverse_binomial_transform` | row of integers |
| `SEQUENCES.MOBIUS_TRANSFORM` | a, out | `rm_sequences_mobius_transform` | row of integers |
| `SEQUENCES.INVERSE_MOBIUS_TRANSFORM` | a, out | `rm_sequences_inverse_mobius_transform` | row of integers |

| `SEQUENCES.RADICAL` | n | `rm_sequences_radical` | integer product |
| `SEQUENCES.ABC_QUALITY` | a, b, c | `rm_sequences_abc_quality` | dimensionless quality |
| `SEQUENCES.ZIGZAG` | n, work | `rm_sequences_zigzag` | integer count |
| `SEQUENCES.ZIGZAG_WORK_LEN` | n | `rm_sequences_zigzag_work_len` | required scratch length |
| `SEQUENCES.PRIME_COUNT` | x, work | `rm_sequences_prime_count` | integer count |
| `SEQUENCES.PRIME_COUNT_WORK_LEN` | x | `rm_sequences_prime_count_work_len` | required scratch length |
| `SEQUENCES.VERSION` | none | `rm_sequences_version` | version text |

## Number types and range limits

All numeric inputs and outputs use double precision. There is no single precision
form. Large results can round; the XLL does not return exact digit text.
Use the Office add-in when you need all result digits.

- A range has 1 through 128 numeric cells. It is read row by row.
- Each `out` or `work` length is an integer from 0 through 128. The minimum
  length for each function is on the main Excel page.
- Signed range terms must be integers strictly between -9e18 and 9e18.
- `FIBONACCI_INDEX` accepts at most 2^64 - 2048.
- Array results fill one row. A result with no cells gives `#NUM!`.
- `IS_PRIME` returns numeric 1 or 0.
- `ZIGZAG(n, work)` and `PRIME_COUNT(x, work)` take a scratch length from 0 through 128.
  Use the matching `WORK_LEN` function to find the minimum; a required length above 128
  cannot be supplied to these bounded wrappers. Work-length helpers can return larger lengths.
- `ABC_QUALITY(a, b, c)` requires positive coprime integers with `a + b = c`.

## Errors

- `#NUM!`: the input is invalid (status 1) or no value exists (status 3), for example a negative
  number or `SEQUENCES.FIBONACCI_INDEX` of a number that is not a Fibonacci number.
- `#VALUE!`: every other status, including overflow of the result type (status 2). Invalid range contents also give `#VALUE!`.

## Build

From a Linux checkout, use Rust with the `x86_64-pc-windows-gnu` target and a
MinGW-w64 C compiler. Run:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release --target x86_64-pc-windows-gnu -p ricemath-sequences-capi
mkdir -p target/xll
x86_64-w64-mingw32-gcc -std=c11 -O2 -Icapi/include -Iexcel-xll/src -static-libgcc -shared excel-xll/src/xll.c target/x86_64-pc-windows-gnu/release/libricemath_sequences_capi.a -lkernel32 -ladvapi32 -lntdll -luserenv -lws2_32 -lbcrypt -o target/xll/ricemath_sequences.xll
```

The output is `target/xll/ricemath_sequences.xll`. The build has no signing step and no
certificate placeholder.

## Unblock and add the file

Do these steps by hand on your computer.

1. Copy `ricemath_sequences.xll` to a trusted folder.
2. The add-in is never code-signed. If the file came from a download, right-click it,
   choose Properties, tick Unblock and choose OK. Do this before you add it.
3. In Excel choose File > Options > Add-ins. Set Manage to Excel Add-ins, choose Go, then Browse,
   and pick the file.
4. Windows SmartScreen or Excel may warn about an unsigned add-in. The warning is expected. Continue
   only for a file that you built yourself.

If you use the Office.js add-in, remove the XLL from the same list first.

## The declarations

The XLL needs the Excel C API types (`XLOPER12` and the callback numbers). The file
`excel-xll/src/xll_abi.h` holds our own text, written from the public reference of the
Excel C API. No Microsoft SDK file is in the tree and none is fetched. Size checks in the
build pin the layout of the types, so a wrong declaration stops the build.

## Example

The harness prints these lines with 12 significant digits. The check compares them with the block below.

<!-- expected output of the XLL harness example -->
```text
=SEQUENCES.TOTIENT(360) -> 96
=SEQUENCES.FIBONACCI(50) -> 12586269025
=SEQUENCES.BINOMIAL(30, 15) -> 155117520
=SEQUENCES.TOTIENT(-1) -> #NUM!
```

## Functions not offered

`MOTZKIN`, `SCHROEDER_LARGE`, `SCHROEDER_SMALL` and `ZIGZAG` offer the
64-bit forms. Overflow gives `#VALUE!`. Their unsigned 128-bit forms and the signed
128-bit `GENOCCHI` result have no exact digit-text representation in this numeric-cell
interface. `BERNOULLI` returns an exact pair of wide integers, while `FACTOR_U128`
returns wide factors, exponents and a remainder; neither has an exact record form here.
`IS_PRIME_U128` needs an exact wide-integer input that a numeric cell cannot preserve.
The 64-bit `factor` record also has no UDF. The per-function reasons are in
[language-coverage.md](language-coverage.md).

## Technical notes

### Build steps in the gate

The gate builds the XLL with these steps, in `tools/gate.sh`:

1. `cargo build --offline --locked --release --target x86_64-pc-windows-gnu -p ricemath-sequences-capi`
2. `x86_64-w64-mingw32-gcc ... -shared excel-xll/src/xll.c` with the static C library as input.
3. The harness steps in "Lint and tests".

### Lint and tests

- C flags: `-std=c11 -O2 -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow`
  and more; the full list is `XLL_FLAGS` in `tools/gate.sh`.
- `clang-tidy` with `excel-xll/.clang-tidy` and `cppcheck` check `excel-xll/src/xll.c` and `excel-xll/tests/harness.c`.
- The harness `target/xll/harness.exe` runs under wine. It plays the part of Excel (the callback), loads the XLL,
  checks every registered row and every UDF, replays the fixture rows, and checks this document.
- The wine prefix is `target/xll/wine`. The gate sets `WINEDLLOVERRIDES="mscoree,mshtml="` so wine
  does not ask to install Mono or Gecko.
- The `WINEDLLOVERRIDES` syntax is `module,module=mode;module=mode`; an empty mode switches the module off.
- The document check reads `docs/excel-xll.md` from the working folder of the gate. It fails when
  an Excel id is missing from this file or when a line of the example differs.
