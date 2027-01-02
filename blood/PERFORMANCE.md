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

## Tuning status

No library function was changed in this step. No speed change is retained, and no attempt is recorded yet. The candidates are the functions in the table above. Each change needs `blood bench --compare before`, `blood test` and the replay, with bit-exact float order kept. The modules that stay untouched are all modules under `blood/sequences/`.
