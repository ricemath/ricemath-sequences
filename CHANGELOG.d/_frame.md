# Release notes

## Unreleased

<!-- parts -->
- A review (with `SKYBUILD_REVIEW_BASE` set) runs only the gate steps of the languages that the change touches, through `tools/gate_scope.py`; a failing step of that shorter gate makes the whole gate run. The merge gate runs every step as before.

- The GitHub check runs with corrected tool versions in the shared gate image.

- The COBOL page shows one complete program (the text of `cobol/examples/example.cob`) and its output. `cobol/build.sh` compiles the program block of the page, runs it and compares its output with the output block, so a page without a complete program fails the COBOL step.
- The R package raises every refused input as an error of class `ricemath_error` that names the input (before, a negative number, a fraction, `NA`, text or a vector of two numbers gave a plain error). The R page gives the complete install steps (`cargo build --release -p ricemath-sequences-capi`, then `R CMD INSTALL r`), and `r/tests/testthat/test-readme-examples.R` runs its examples in order.
- Pages for Kotlin, PHP, Swift and Visual Basic say that the package is in preparation and name the page to use now; the Languages line links to them, and the gate has a step for each.

- The C shared library names itself (`libricemath_sequences_capi.so` on Linux, `@rpath/libricemath_sequences_capi.dylib` on macOS), so a program finds it in the folder where you install it, not in the build folder; the release checks this and runs the library from a new folder.

- Every wheel job stages `LICENSE-MIT`, `LICENSE-APACHE` and `NOTICE` into `python/` with `tools/python/stage_licences.sh` before `maturin build`, and checks its wheels with `tools/python/check_wheel_licences.py` before the upload. A Rust test (`tests/wheel_licences.rs`) refuses a workflow step that builds a wheel without the stage call, or a wheel job without the check.

- `NOTICE` has the licence texts of the crates that the compiled packages contain (section "Licence texts of the code that compiled packages contain"), written by `tools/third_party_notices.py`; the gate runs it with `--check`. The wheel carries `LICENSE-MIT`, `LICENSE-APACHE` and `NOTICE` (`license-files` in `python/pyproject.toml`); `go/NOTICE` equals the root `NOTICE`.

- The README examples test skips with a printed line when `rustc` builds for another processor or system than the running test program (for example an emulated job). On a native machine, and always when `RICEMATH_REPO_TESTS=1` is set, the examples are built and checked as before.
- The C header declares the 128-bit functions only when the compiler defines `__SIZEOF_INT128__`, so the Microsoft compiler `cl` can use the other functions. The header defines `RM_SEQUENCES_NO_INT128` as 1 on such compilers. The C smoke test runs a second time without 128-bit integers. The generated header and the generator's output are otherwise unchanged for GCC and Clang.
- The gate and the release CI test the crate package as a user gets it: unpacked, with no python3, node or git; tests of the repository itself (version gate, validation report, lint, docs, oracle, sverif) are left out of the package and run in the gate.

- The GitHub gate runs for pushes to `main`, `dev-*` and `release/**`, for tags and for pull requests; task branches are gated on our own computers before the merge, and a new push cancels the older gate run of the same branch.

- Rust has `factor`, `factor_u128`, `is_prime_u128` (Baillie-PSW above 2^64), `radical` and `abc_quality` (module `factor`). The C library has all five (`rm_sequences_is_prime_u128`, `rm_sequences_factor`, `rm_sequences_factor_u128`, `rm_sequences_radical`, `rm_sequences_abc_quality`, with its page `docs/c-api.md`); Python (ctypes and pyo3) has all five, and MATLAB and Octave have `is_prime_u128`, `radical` and `abc_quality`. Go and Ada have all five (`go/factor.go`, `Ricemath_Sequences.Factorization`). WebAssembly, JavaScript and Excel name the reason; the other languages follow.
- The gate's "Ada: gnatcheck" step prints each `file:line:column` finding from `gnatcheck.out` when it fails, and deletes the old `gnatcheck.out` before it runs.
- MATLAB and Octave have `zigzag`, `zigzag_u128`, `bernoulli` and `genocchi`; the gateway makes their work memory from `n`. `prime_count` stays out of MATLAB and Octave, with its reason in `docs/matlab.md`. A MATLAB test reads the C header and names any C function that has no MATLAB function and no listed reason.
- C# and Fortran have `motzkin`, `schroeder_large`, `schroeder_small`, `zigzag`, `bernoulli` and `genocchi` (Fortran also `prime_count`); Excel XLL has `MOTZKIN`, `SCHROEDER_LARGE` and `SCHROEDER_SMALL`; COBOL has a test program and a copybook for the named numbers and a coverage check. Each folder replays `tests/generated/named_numbers.tsv`.
- Ada has `Mobius`. R, Perl and Java have `motzkin`, `schroeder_large`, `schroeder_small`, `zigzag`, `bernoulli` and `genocchi` (exact results, replayed against `tests/generated/named_numbers.tsv`); each language has a test that reads the C header and names a missing function.
- Rust has `motzkin`, `schroeder_large`, `schroeder_small`, `zigzag`, `bernoulli`, `genocchi` (module `combinatorial`) and `prime_count` (module `primes`), all exact, with caller work memory. The C library has all of them (`rm_sequences_motzkin`, `_u128` forms, `rm_sequences_bernoulli` and more), and MATLAB and Octave have the ones without a work buffer. The other languages follow.
- Python: the wheels workflow builds a source package and wheels for free-threaded Python 3.14t (artifacts `extra-*`, not published); the ctypes layer loads the C functions from the pyo3 module file when no C library exists.

- Fortran has a user page (`fortran/README.md`). The gate builds and runs the Fortran tests and example. The binding is fixed: `rm_error_kind_name` and `rm_version` no longer stop on a second call. `fibonacci_index` stays out of COBOL (a 128-bit value by value), as `cobol/README.md` says.

- The C release has archives for Windows on ARM64 and for the `x86-64-v3` and `x86-64-v4` levels on Linux and Windows; the normal archives stay baseline.
- Ada has `Totient`, `Divisor_Count`, `Divisor_Sigma`, `Omega` and `Big_Omega` in `Ricemath_Sequences.Arithmetic`, with the same exact results as the Rust functions. `Mobius` is in Ada too.

- `is_prime` uses Montgomery form for odd numbers, 1.7 to 6.5 times faster on 64-bit primes, depending on the processor (see [benchmarks](docs/benchmarks.md#montgomery-form-for-odd-moduli)). Results are unchanged.

- `primes_into` and `nth_prime` use a segmented sieve with fixed stack storage for faster prime lists, 42 to 151 times faster for 100,000 primes, depending on the processor (see [benchmarks](docs/benchmarks.md#prime-lists)). Results and input rules are unchanged.

- The C library (`capi/`) has a documented ABI for all 38 sequence functions and 3 helpers, with a checked static and shared example. Build it from a checkout, as `docs/c-api.md` shows.

## Python 0.1.2 (2026-12-14)

- New pages. Each function has a section in plain words with its inputs, its result, its errors and an example.
- No change to the functions or their results.
- JavaScript and TypeScript (npm) 0.1.2: 2026-12-24
- Go 0.1.2: 2026-12-17
- Perl (CPAN) 0.1.2: 2026-12-17
- C library archives 0.1.2: 2026-12-17

## Rust 0.1.2 (2026-12-14)

- New pages. Each function has a section in plain words with its inputs, its result, its errors and an example.
- No change to the functions or their results.

## JavaScript and TypeScript 0.1.1 (2026-12-12)

- First release on npm as `@ricemath/sequences`.
- A WebAssembly module with a JavaScript wrapper and types for all 38 sequence functions.
- A checked Node example in `docs/wasm.md`.

## Python 0.1.1 (2026-12-11)

- First release on PyPI as `pyrmathsequences`.
- A `ctypes` package for all 38 sequence functions. The results are exact.
- A checked example in `docs/python.md`.

## Rust 0.1.1 (2026-12-08)

- A new release of the `ricemath-sequences` crate on crates.io. It keeps the 38 functions of 0.1.0.

## Rust 0.1.0 (2026-12-08)

- First release on crates.io as `ricemath-sequences`. The crate has no dependency.
- 38 functions for exact sequence values. Each function is available at the crate root:
  - Fibonacci: `fibonacci`, `lucas`, `fibonacci_into`, `fibonacci_index`.
  - Counting: `binomial`, `catalan`, `bell`, `stirling2`, `stirling1`.
  - Factorials and figurate numbers: `factorial`, `double_factorial`, `subfactorial`, `polygonal`, `pyramidal`, `polygonal_index`.
  - Partitions: `partitions_into`, `distinct_partitions_into`.
  - Primes: `is_prime`, `next_prime`, `prev_prime`, `primes_into`, `nth_prime`.
  - Divisors: `totient`, `mobius`, `divisor_count`, `divisor_sigma`, `omega`, `big_omega`.
  - Transforms: `binomial_transform`, `inverse_binomial_transform`, `mobius_transform`, `inverse_mobius_transform`, `euler_transform`, `inverse_euler_transform`.
  - Recurrences: `berlekamp_massey`, `linear_recurrence_nth`, `linear_recurrence_nth_mod`, `guess_linear_recurrence`.
- Every result is exact. A result that does not fit the output type gives an `Overflow` error and never a wrong value.
- The output types are `u64` and `u128` where a function is generic.
