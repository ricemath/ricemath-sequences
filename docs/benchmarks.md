# Performance measurements

## Prime lists

Measured on 2026-12-23 with rustc 1.100.1 and release optimization, on an x86-64 processor
(processor family: x86-64; the machine is not named). Each time is
the minimum of five runs in one process, using `Instant`. Both versions use the
same compiler and build options. The comparison retains the original scalar
walk in the test: 2, then each odd integer tested with `is_prime`.
Output buffers are allocated before timing. `black_box` retains inputs and results;
exact output equality is checked outside the timed region.

The speedup depends on the processor: the measurement above gave 145.9× to 150.5×, and the same commands on a newer x86-64 processor gave 42× to 47× (audit of 2026-12-27; its rustc version was not recorded). The range for prime lists is therefore 42× to 151×.

| Operation | Prime count / one-based index | Original walk | Segmented sieve | Speedup |
|---|---:|---:|---:|---:|
| `primes_into` | 100,000 | 501.070399 ms | 3.329327 ms | 150.5× |
| `nth_prime` | 100,000 | 493.893570 ms | 3.384366 ms | 145.9× |

Method: processor family x86-64 (the machine is not named); rustc 1.100.1; measured 2026-12-23; release build. The command is the one under "Reproduce" below.

Reproduce the comparison. It prints both times and both ratios, and checks that the outputs are equal. It asserts no time:

```sh
nice -n 10 cargo test --offline --locked -j 2 --release --test primes_segmented -- --ignored --nocapture
```

The sieve keeps 16 KiB of odd-candidate flags and 4 KiB of base-divisor flags on
the stack, plus counters. It allocates no heap memory and needs no caller scratch
buffer. Each segment spans 32,768 integers. Base flags cover odd divisors through
8193; larger divisors use the exact primality test, retaining the full input range.
The speedup is a measurement for this size and build, not a guarantee for every
platform or list length. Small calls also pay for initializing the fixed buffers.
No SIMD, assembly or floating-point arithmetic is used.

## Montgomery form for odd moduli

`pow_mod` and `is_prime` use the Montgomery form for an odd modulus above 1. An even
modulus keeps the plain method. Each result is an integer, so the new and the plain code
give the same bits; the tests compare them on odd moduli of every bit length from 2 to 64
and on moduli near 2^63 and 2^64.

| Operation | Input | Plain method | Montgomery form | Speedup |
|---|---|---:|---:|---:|
| `is_prime` | 2,000 primes near 2^63 | 47.3 µs per call | 7.3 µs per call | 6.5× |

Method: processor family x86-64 (the machine is not named); rustc 1.100.1; 2026-12-23; a release build. The time is the minimum of five runs in one process, using
`Instant`, over the same 2,000 inputs. Each time is divided by 2,000 to give the
per-call figure. The plain method is a copy of the code before this change, kept in the test.

The speedup depends on the processor: this measurement gave 6.5×, and the same command on a newer x86-64 processor gave 1.7× (audit of 2026-12-27; its rustc version was not recorded). The range for `is_prime` is therefore 1.7× to 6.5×.

Reproduce the comparison (it prints both times and the ratio and asserts no time):

```sh
nice -n 10 cargo test --offline --locked -j 2 --release --lib bench_is_prime -- --ignored --nocapture
```

## Go port: prime lists

The Go port (`go/`) uses the same segmented sieve and Montgomery form as the Rust crate. Results are exact integers and equal the old code on every tested input.

| Operation | Prime count | Original walk | Segmented sieve | Speedup |
|---|---:|---:|---:|---:|
| `PrimesInto` | 100,000 | 2915.7 ms | 5.2 ms | 558× |

Method: processor family x86-64 (the machine is not named); Go toolchain not recorded; date not recorded in this section. Command: `go test -run xxx -bench 'PrimesInto100000|OldPrimeWalk' -benchtime 3x` in `go/`. The processor changes this ratio as it changes the Rust ratio. The original walk is a copy of the old code kept in `go/primes_test.go`. The figure is for this size and build, not a guarantee for every platform.

The Ada port (`ada/`) uses the same sieve. A timing for it is not yet recorded here.

## Batch API and SIMD: candidate review

Result: no function qualifies. This crate has no batch API and no SIMD kernel.

## Why

The plan for the batch API asks for lanes that match the scalar function bit for bit
(`to_bits`) in f64 and f32. This crate has no f64 or f32 function. Every result is an exact
integer (`u64`, `u128`, `i128`, or a `Uint` type) or `Error::Overflow`. There is no float lane
to compare. A SIMD kernel would also need `unsafe` code, and the crate keeps `forbid(unsafe_code)`.

## Candidates

| Function | Left out because |
|---|---|
| `polygonal`, `pyramidal` | Fixed integer arithmetic, but each step is a checked 128-bit multiply or add. AVX2 and NEON have no 128-bit lane and no overflow flag. A lane kernel could not give the same `Error::Overflow` per lane. |
| `polygonal_index` | Uses an integer square root and a division check. Not a fixed sequence of add and multiply. |
| `fibonacci`, `lucas`, `binomial`, `catalan`, `bell`, `stirling1`, `stirling2`, `factorial`, `double_factorial`, `subfactorial` | The work grows with the input and uses checked wide integers. No fixed sequence. |
| `totient`, `mobius`, `divisor_count`, `divisor_sigma`, `omega`, `big_omega` | Factorization by trial division with early stop. |
| `is_prime`, `next_prime`, `prev_prime` | Exact scalar primality test or search with early stop. |
| `nth_prime`, `primes_into` | Exact integer segmented sieve; no floating-point lanes. |
| `binomial_transform`, `mobius_transform` and their inverses | Already slice in, slice out. Each output depends on earlier ones, and checked `i128` sums must keep their order. |
| `fibonacci_into`, `fibonacci_index` | A running recurrence, and a search. |

## Next step

A batch API fits this crate only if the owner adds a float function or decides on integer
lanes with a per-lane overflow rule. Parts 2 to 4 of the plan depend on part 1 and are not started.
