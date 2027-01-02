# Performance of the Blood port

This page is for developers of the library. It holds measurement notes, not state of the factory.

## Benchmarks

`blood/bench/` (package `bench`, never published) has one `bench_NAME(mut b: std.perf.Bencher) -> u64` function for 40 of the 74 public functions. Each function uses a fixed input taken from a case of `examples/blood_table.rs` and returns a value that depends on the result, so the compiler keeps the call.
The Blood step of the gate only compiles the package with `blood check` (and lints it). It runs no benchmark and compares no time, because time differs between computers.

Run by hand: `BLOOD_TOOLCHAIN_AUTO=0 BLOOD_OFFLINE=1 blood bench --samples 5` in `blood/`. Use `--save TAG` and `--compare TAG` to compare two runs. Keep the files that the tool saves (the `.blood` folder) out of git.

## Functions without a benchmark

Only 40 functions are benchmarked. The functions that are not benchmarked are: `abc_quality`, `abc_quality_f32`, `bell_u128`, `berlekamp_massey`, `bernoulli`, `binomial_transform`, `distinct_partitions_into_u128`, `divisor_sigma_u128`, `double_factorial_u128`, `error_message`, `euler_transform`, `factor_u128`, `fibonacci_index`, `fibonacci_into_u128`, `genocchi`, `guess_linear_recurrence`, `inverse_binomial_transform`, `inverse_euler_transform`, `inverse_mobius_transform`, `is_prime_u128`, `linear_recurrence_nth`, `linear_recurrence_nth_mod`, `mobius_transform`, `motzkin_u128`, `partitions_into_u128`, `polygonal_u128`, `prime_count_work_len`, `pyramidal_u128`, `schroeder_large_u128`, `schroeder_small_u128`, `stirling1_u128`, `subfactorial_u128`, `zigzag_u128`, `zigzag_work_len`.
They are the helpers, the wide variants of functions that have a benchmark for the narrow variant, and the functions that need a larger input setup.

## Measurement notes

- Line samples were not available: the kernel setting `perf_event_paranoid` is 4 on these computers, so `blood profile --lines` was not used. Use `blood bench` two times or more, `blood profile --alloc` and reading of the code instead.
- This task adds the benchmarks only. It changes no library function, and no optimization is recorded here yet. Record each later change with the values before and after, the range of the runs and each change that was tried.

## Baseline before tuning

Two `blood bench --save` runs (`before`, `before2`) in `blood/bench/` on one computer, `-O3`, with `BLOOD_TOOLCHAIN_AUTO=0 BLOOD_OFFLINE=1`. Values are min..max of the samples in ns per call. The saved files stay out of git.

| Benchmark | Run 1 | Run 2 |
| --- | --- | --- |
| `bench_motzkin` | 236826..238775 | 241321..426180 (range above 10 %, so it is a range, not one number) |
| `bench_schroeder_small` | 346055..347227 | 345014..347732 |
| `bench_schroeder_large` | 344715..347369 | 342379..346825 |
| `bench_zigzag` | 337.6..338.4 | 337.7..338.6 |
| `bench_primes_into` | 20374..20443 | 20396..20470 |
| `bench_nth_prime` | 22889..22949 | 23025..23550 |
| `bench_prime_count` | 9127.9..9146.1 | 9198.0..9424.4 |
| `bench_is_prime` | 9930.6..10009 | 10321..11085 |
| `bench_fibonacci` | 72.69..114.3 | 83.57..101.0 |

Most of the time is in `motzkin`, `schroeder_small`, `schroeder_large`, `primes_into`, `nth_prime`, `prime_count` and `is_prime`. Run-to-run differences of the other functions are below 10 % of the minimum, except `fibonacci` (range written above).

## Comparison before and after

Environment: compiler `blood 0.0.25`, Linux, x86_64, `-O3`. Commands (in `blood/bench/`, with `BLOOD_TOOLCHAIN_AUTO=0 BLOOD_OFFLINE=1`, `ulimit -v 8388608`, `nice -n 10`): `blood bench --samples 5 --save before`, then `blood bench --samples 5 --compare before` and `blood bench --samples 5 --save after`. The before files of the earlier task were transient and not available, so the before baseline was recreated from the unchanged head (no library function changed). Values are median ns per call; four runs in all: runs 1 and 2 as before, runs 3 and 4 as after. Where the runs of one side differ by more than 10 %, the range is written.

| Benchmark | Before (runs 1, 2) | After (runs 3, 4) |
| --- | --- | --- |
| `bench_bell` | 481.3..815.7 (range) | 511.5..662.3 (range) |
| `bench_big_omega` | 112.4..227.3 (range) | 88.65..160.5 (range) |
| `bench_binomial` | 862..1090.4 (range) | 1118.5..2005.5 (range) |
| `bench_binomial_u128` | 3306.6 | 3315.9 |
| `bench_catalan` | 761.4..962 (range) | 963.6..1770.3 (range) |
| `bench_catalan_u128` | 2699.3..3439.2 (range) | 3431.8..6312.9 (range) |
| `bench_distinct_partitions_into` | 1614.4..2049.8 (range) | 1596.1..2052.5 (range) |
| `bench_divisor_count` | 89.21..121 (range) | 113.7..192.7 (range) |
| `bench_divisor_sigma` | 147.6..182.8 (range) | 183..293.4 (range) |
| `bench_double_factorial` | 196..279.7 (range) | 183.7..280.1 (range) |
| `bench_factor` | 112.3..131 (range) | 100.5..131.4 (range) |
| `bench_factorial` | 272.8 | 305.6..357.1 (range) |
| `bench_factorial_u128` | 119.7..166 (range) | 166 |
| `bench_fibonacci` | 85.5 | 116.1..133.4 (range) |
| `bench_fibonacci_into` | 141.7..183.1 (range) | 183.2 |
| `bench_fibonacci_u128` | 157.8..182.3 (range) | 201.1 |
| `bench_is_prime` | 7283.5..9207.6 (range) | 9228.7 |
| `bench_lucas` | 86.55..163.5 (range) | 86.11..109.5 (range) |
| `bench_lucas_u128` | 157.6..200.9 (range) | 200.8 |
| `bench_mobius` | 100.8..300.8 (range) | 94.99..131.1 (range) |
| `bench_motzkin` | 2021.2..2324.5 (range) | 2321.5..4397.1 (range) |
| `bench_next_prime` | 2226.8 | 2834.9 |
| `bench_nth_prime` | 11552 | 14746 |
| `bench_omega` | 126.4..183.5 (range) | 158.6..206.5 (range) |
| `bench_partitions_into` | 1582.4 | 2022.9..3174.1 (range) |
| `bench_polygonal` | 14.73 | 15.08..18.77 (range) |
| `bench_polygonal_index` | 186.8..345.4 (range) | 237.7 |
| `bench_prev_prime` | 2335.9..2983 (range) | 2341.2..2979.8 (range) |
| `bench_prime_count` | 21932 | 22325..27976 (range) |
| `bench_primes_into` | 1165.5..2728.2 (range) | 1487.5..2163.8 (range) |
| `bench_pyramidal` | 37.17..88.06 (range) | 48.14 |
| `bench_radical` | 110.3 | 110.2..140.8 (range) |
| `bench_schroeder_large` | 3009.5..3328.9 (range) | 2580.9 |
| `bench_schroeder_small` | 2330.2..2632.1 (range) | 2971.2 |
| `bench_stirling1` | 459.6..576.2 (range) | 582.8 |
| `bench_stirling2` | 576.2..1059.2 (range) | 576..847.7 (range) |
| `bench_stirling2_u128` | 1469.3..2002.6 (range) | 2443.4..3605.7 (range) |
| `bench_subfactorial` | 92.43..116.4 (range) | 150.8..214.2 (range) |
| `bench_totient` | 126.3 | 125.7 |
| `bench_zigzag` | 416 | 416.4..543.9 (range) |

Because no library code changed between the two sides, every difference in the table is noise of the computer (shared machine, no pinned frequency), not a gain or a loss. `--compare` also printed `CHECKSUM_MISMATCH` for some benchmarks: the tool picks the iteration count at each run, so the returned checksum differs between runs. It is not a change of a result.

## Changes, gains and tried changes

- Gain: none. No function is faster after a change, because no change was made. The variation of single runs (for example `bench_motzkin`, `bench_nth_prime`, `bench_zigzag`) is larger than 10 %, so a gain below that noise is not claimed.
- Tried and no gain: none was tried in this task; no change was made for a gain below the noise of the tool.
- Slower for clearer code: none.
- Omitted under the 40-benchmark cap: the functions listed above under "Functions without a benchmark".
- Modules left unchanged: all modules under `blood/sequences/`.

## Tuning status

No library function was changed in this step. No speed change is retained, and no attempt is recorded yet. The candidates are the functions in the table above. Each change needs `blood bench --compare before`, `blood test` and the replay, with bit-exact float order kept. The modules that stay untouched are all modules under `blood/sequences/`.
