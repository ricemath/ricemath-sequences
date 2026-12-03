# C library

`capi/` is a thin C ABI over 38 Rust sequence functions, with 3 additional
error/version helpers. It has no formula of its own: successful integer outputs
have the bits of the corresponding Rust result. Generic unsigned functions use
the Rust `u64` specialization. The package is not published.

## Build and link

From the checkout root, build the static and shared libraries:

```sh
cargo build --release -p ricemath-sequences-capi
```

The following Linux commands use a C99 compiler with native `__int128` support
(for example GCC or Clang). The header exposes that extension as
`rm_sequences_u128` and `rm_sequences_i128`; a compiler without it cannot use
this ABI. Libraries and the application must target the same architecture.

Static linking (the Rust archive still needs the system libraries shown):

```sh
mkdir -p target/capi
cc -std=c99 -I capi/include capi/examples/example.c \
  target/release/libricemath_sequences_capi.a -ldl -lpthread -lm \
  -o target/capi/example-static
target/capi/example-static
```

Shared linking, with a runtime search path relative to the executable:

```sh
cc -std=c99 -I capi/include capi/examples/example.c \
  -L target/release -lricemath_sequences_capi \
  -Wl,-rpath,'$ORIGIN/../release' -o target/capi/example-shared
target/capi/example-shared
```

On Linux the shared library is `target/release/libricemath_sequences_capi.so`.
Keep it at the runtime search path, or set the loader's search path for your
installation. These commands describe the Linux layout checked by the gate.

Include `ricemath_sequences.h` from `capi/include/`. It also supports C++11
through `extern "C"`. The header is generated from `capi/src/lib.rs`:

```sh
python3 -I tools/gen_capi.py
python3 -I tools/gen_capi.py --check
```

Do not edit the generated header by hand. The gate checks it against the source
and compares its function names with the shared library's exported symbols.

## Names, types and storage

A Rust function `name` becomes `rm_sequences_name`. The C ABI uses fixed-width
integers: `u64` is `uint64_t`, `u32` is `uint32_t`, `i8` is `int8_t`, `usize` is
`size_t`, and `i128`/`u128` use the native types above. Booleans are `int32_t`
zero or one. There is no floating-point sequence API; the example converts small
results to `double` only to print them with `%.15g`. For large exact integers,
print the integer type directly, without conversion to `double`.

Each sequence function returns an `int32_t` status. A scalar result is written
through `out`; a slice is a pointer and an element count, not a byte count.
The final argument is always `RmSequencesErrorDetail *detail`, which may be
`NULL`. Helpers have no detail argument. An optional result uses `found`:
on success, 1 means present; 0 means absent and the value or written count is 0.
Absence in a membership or guess call is a successful result, not `NO_VALUE`.

The caller owns output and scratch buffers. Non-null pointers must be aligned,
valid for their types and lengths, and writable where required. Even a zero-length
slice needs a valid non-null pointer; slice byte sizes must fit `isize::MAX`.
Mutable buffers, scalar outputs and detail must not overlap one another or input
slices. Null checks cannot detect dangling pointers or incorrect lengths.

Scalar outputs and option flags are written only on success. Slice operations
may modify buffers before an error; after an error, do not use their contents as
results. Scratch storage is temporary. Input rules and checked-overflow rules
are those of the corresponding Rust function in [the function index](../README.md#function-index)
and its module documentation/specification. An integer that does not fit the
selected output type, or a checked intermediate required by the method, yields
`OVERFLOW`; it is never wrapped or saturated.

## Return codes and details

Success is `RM_SEQUENCES_OK` (0). An error code is
`kind + 256 * (position + 1)` when an argument is identified; otherwise it is
just `kind`. Here `position` is the zero-based position in the C parameter list,
including pointer/length pairs and output parameters. Decode it as
`code / 256 - 1`; -1 means no argument position. Extract the kind with
`rm_sequences_error_kind(code)` (the low 8 bits), not by comparing the full code
to a kind constant. `rm_sequences_error_kind_name(code)` accepts the full code.

| Constant (`RM_SEQUENCES_` prefix) | Kind | Name | Meaning |
|---|---|---|---|
| `OK` | 0 | `ok` | Success |
| `INVALID_INPUT` | 1 | `invalid_input` | Core domain or buffer-length error |
| `OVERFLOW` | 2 | `overflow` | Exact result or required intermediate does not fit |
| `NO_VALUE` | 3 | `no_value` | Core cannot supply a value, such as a prime below 2 |
| `NULL_POINTER` | 4 | `null_pointer` | A required pointer is null |
| `PANIC` | 5 | `panic` | Internal panic caught in the default `std` build |
| `UNKNOWN_ERROR` | 6 | `unknown_error` | An unknown core error variant |

Unrecognized kind numbers have the name `unknown`. Returned names and the
version string have static lifetime; do not free or modify them. Panic catching
requires unwinding; an aborting panic cannot become an error code.

`RmSequencesErrorDetail` has the following fields in header order:

| Field | C type | Meaning |
|---|---|---|
| `code` | `int32_t` | Full encoded return code |
| `set` | `uint32_t` | Bit mask identifying populated numeric fields |
| `expected`, `found`, `index` | `uint64_t` | Numeric context when its mask bit is set |
| `expected_value`, `found_value` | `double` | Floating context when its mask bit is set |
| `field` | `char[32]` | Core argument name, or C argument name for a null pointer |
| `reason` | `char[128]` | Explanation |

The mask bits are `RM_SEQUENCES_DETAIL_EXPECTED` (1), `FOUND` (2), `INDEX` (4),
`EXPECTED_VALUE` (8), and `FOUND_VALUE` (16), each with the same
`RM_SEQUENCES_DETAIL_` prefix. Current core error variants supply text only,
so `set` and the numeric fields are zero. `field` and `reason` contain
zero-terminated UTF-8; text is truncated at a character boundary if necessary.
On success the entire detail's fields are zeroed. On error detail is written
once after the call; it is not a global last-error buffer.

## Threads

The library stores no error state. Independent calls may run on different threads
with separate output, work and detail storage. Do not access a call's mutable
storage concurrently. Read-only input may be shared when it cannot overlap any
mutable storage used by a call. Each thread reads its own detail directly;
no last-error lookup or thread-local error state is needed.

## Function table

The table lists the 38 sequence functions and 3 helpers. Names are complete C
symbols; Rust names are root exports of `ricemath_sequences`. Arguments omit the
final optional `detail` pointer. `out`, `work`, `written` and `found` denote
pointers; array types are specified in the output column or argument cell.
Lengths have type `size_t`; `written` points to `size_t`, and `found` points to
`int32_t`. The header gives the full declarations.

| C function | Arguments (in C order, before detail) | Outputs on success | Rust function |
|---|---|---|---|
| `rm_sequences_totient` | `uint64_t n, out` | `uint64_t` | `totient` |
| `rm_sequences_mobius` | `uint64_t n, out` | `int8_t` | `mobius` |
| `rm_sequences_divisor_count` | `uint64_t n, out` | `uint64_t` | `divisor_count` |
| `rm_sequences_divisor_sigma` | `uint32_t k, uint64_t n, out` | `uint64_t` | `divisor_sigma::<u64>` |
| `rm_sequences_omega` | `uint64_t n, out` | `uint32_t` | `omega` |
| `rm_sequences_big_omega` | `uint64_t n, out` | `uint32_t` | `big_omega` |
| `rm_sequences_binomial` | `uint64_t n, uint64_t k, out` | `uint64_t` | `binomial::<u64>` |
| `rm_sequences_catalan` | `uint32_t n, out` | `uint64_t` | `catalan::<u64>` |
| `rm_sequences_bell` | `uint32_t n, out` | `uint64_t` | `bell::<u64>` |
| `rm_sequences_stirling2` | `uint32_t n, uint32_t k, out` | `uint64_t` | `stirling2::<u64>` |
| `rm_sequences_stirling1` | `uint32_t n, uint32_t k, out` | `uint64_t` | `stirling1::<u64>` |
| `rm_sequences_factorial` | `uint32_t n, out` | `uint64_t` | `factorial::<u64>` |
| `rm_sequences_double_factorial` | `uint32_t n, out` | `uint64_t` | `double_factorial::<u64>` |
| `rm_sequences_subfactorial` | `uint32_t n, out` | `uint64_t` | `subfactorial::<u64>` |
| `rm_sequences_polygonal` | `uint32_t s, uint64_t n, out` | `uint64_t` | `polygonal::<u64>` |
| `rm_sequences_pyramidal` | `uint32_t s, uint64_t n, out` | `uint64_t` | `pyramidal::<u64>` |
| `rm_sequences_polygonal_index` | `uint32_t s, uint64_t x, out, found` | `uint64_t` index, flag | `polygonal_index` |
| `rm_sequences_fibonacci` | `uint32_t n, out` | `uint64_t` | `fibonacci::<u64>` |
| `rm_sequences_lucas` | `uint32_t n, out` | `uint64_t` | `lucas::<u64>` |
| `rm_sequences_fibonacci_into` | `out, out_len` | `uint64_t[out_len]` | `fibonacci_into::<u64>` |
| `rm_sequences_fibonacci_index` | `rm_sequences_u128 x, out, found` | `uint32_t` index, flag | `fibonacci_index` |
| `rm_sequences_partitions_into` | `out, out_len` | `uint64_t[out_len]` | `partitions_into::<u64>` |
| `rm_sequences_distinct_partitions_into` | `out, out_len` | `uint64_t[out_len]` | `distinct_partitions_into::<u64>` |
| `rm_sequences_primes_into` | `out, out_len` | `uint64_t[out_len]` | `primes_into` |
| `rm_sequences_is_prime` | `uint64_t n, out` | `int32_t` boolean | `is_prime` |
| `rm_sequences_next_prime` | `uint64_t n, out` | `uint64_t` | `next_prime` |
| `rm_sequences_prev_prime` | `uint64_t n, out` | `uint64_t` | `prev_prime` |
| `rm_sequences_nth_prime` | `uint32_t n, out` | `uint64_t` | `nth_prime` (C index widened to Rust `u64`) |
| `rm_sequences_binomial_transform` | `const rm_sequences_i128 *a, a_len, out, out_len` | `rm_sequences_i128[a_len]` | `binomial_transform` |
| `rm_sequences_inverse_binomial_transform` | `const rm_sequences_i128 *a, a_len, out, out_len` | `rm_sequences_i128[a_len]` | `inverse_binomial_transform` |
| `rm_sequences_mobius_transform` | `const rm_sequences_i128 *a, a_len, out, out_len` | `rm_sequences_i128[a_len]` | `mobius_transform` |
| `rm_sequences_inverse_mobius_transform` | `const rm_sequences_i128 *a, a_len, out, out_len` | `rm_sequences_i128[a_len]` | `inverse_mobius_transform` |
| `rm_sequences_euler_transform` | `const rm_sequences_i128 *a, a_len, out, out_len, work, work_len` | `rm_sequences_i128[a_len]`; work is `rm_sequences_i128[]` | `euler_transform` |
| `rm_sequences_inverse_euler_transform` | `const rm_sequences_i128 *b, b_len, out, out_len, work, work_len` | `rm_sequences_i128[b_len]`; work is `rm_sequences_i128[]` | `inverse_euler_transform` |
| `rm_sequences_berlekamp_massey` | `const uint64_t *seq, seq_len, uint64_t p, out, out_len, work, work_len, written` | `uint64_t` coefficients, count; work is `uint64_t[]` | `berlekamp_massey` |
| `rm_sequences_guess_linear_recurrence` | `const rm_sequences_i128 *seq, seq_len, out, out_len, work, work_len, written, found` | `rm_sequences_i128` coefficients, count, flag; work is `uint64_t[]` | `guess_linear_recurrence` |
| `rm_sequences_linear_recurrence_nth` | `const rm_sequences_i128 *coeffs, coeffs_len, const rm_sequences_i128 *init, init_len, uint64_t n, work, work_len, out` | `rm_sequences_i128` term; work is `rm_sequences_i128[]` | `linear_recurrence_nth` |
| `rm_sequences_linear_recurrence_nth_mod` | `const uint64_t *coeffs, coeffs_len, const uint64_t *init, init_len, uint64_t n, uint64_t p, work, work_len, out` | `uint64_t` term; work is `uint64_t[]` | `linear_recurrence_nth_mod` |
| `rm_sequences_error_kind` | `int32_t code` (no detail) | Returns `int32_t` kind | C boundary helper |
| `rm_sequences_error_kind_name` | `int32_t code` (no detail) | Returns static `const char *` | C boundary helper |
| `rm_sequences_version` | `void` (no detail) | Returns static `const char *` | `VERSION` constant |

For transforms, `out_len` must be at least the input length N; the binomial pair
accepts at most 128 terms. Euler work needs at least N entries. Berlekamp-Massey
needs prime `p`, residues below `p`, `out_len >= N` and `work_len >= 2*N + 2`.
Guessing needs `out_len >= N` and `work_len >= 5*N + 2`. Recurrence evaluation
needs nonempty coefficients of length L and exactly L initial terms; work needs
L entries for exact evaluation or 4*L for modular evaluation. Modular evaluation
requires `p >= 2` and residues below `p`. Output tails beyond the returned count
or the input length are not additional results.

## Example

[The C99 program](../capi/examples/example.c) calls five modules, checks status
before printing each result with `%.15g`, and reports an invalid input with its
full code, kind, name, zero-based parameter position and detail text.
`tools/gate.sh` links it statically and dynamically and compares both runs with
the following captured output. The comparison also requires a nonempty block.

<!-- expected output of capi/examples/example.c -->
```text
fibonacci(10) = 55
binomial(10, 3) = 120
factorial(6) = 720
totient(36) = 12
next_prime(100) = 101
totient(0): code=257 kind=1 name=invalid_input position=0 field=n reason=must be positive
```
