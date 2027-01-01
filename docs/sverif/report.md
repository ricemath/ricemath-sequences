# SVERIF verification report

Assessment date: 2027-01-01. Assessed base: `680532924ca27aaa43a2f1e38d17e1c4092e9239`, with the repair changes already present in the assigned checkout. Grade **B**: F2 remains open because D5.20's four-surface boundary claim exceeds the checks supplied; F5 records two criteria superseded by the expanded base. D5.5 and D5.21 are independently confirmed. No implementation was changed. This finite assessment covers the original 38-function slice; later API additions are outside that slice.

Evidence abbreviations: `sverif::` names a test in `tests/sverif.rs`. The retained generator output has 272 rows over the original 38 functions. Its header records the generator's package versions; the local mpmath import succeeds (1.3.0). No oracle value was transcribed or regenerated for this recheck. Commands below ran offline with Cargo `--offline --locked -j 2` and `nice -n 10` for builds and tests.

Recheck results (2027-01-01):

- `cargo test --offline --locked -j 2 --test sverif`: 50 passed, 0 failed, 0 ignored after adding the report-grade invariant. The new invariant first failed on the stale report (B footer with no explicit open graded finding), then passed after the evidence update.
- `cargo test --offline --locked -j 2 -p ricemath-sequences-capi --test replay`: 13 passed, 0 failed, 0 ignored, including native wide integers, C argument order and the existing overflow checks.
- `cargo test --offline --locked -j 2 --test fibonacci --test doc_examples`: 7 Fibonacci tests and 17 documentation examples passed.
- `cargo fmt --all --check` and `cargo clippy --offline --locked -j 2 --test sverif -- -D warnings`: passed.
- `cargo test --offline --locked -j 2 --lib arith::`: 18 passed, 0 failed, 1 ignored (a timing benchmark with an explicit reason, not an open finding).
- `node wasm/tests/fresh-replay.mjs target/wasm32-unknown-unknown/release/ricemath_sequences_wasm.wasm`: 272 fresh rows, 38 names, 8 statuses and 13 u64 limits passed, including the new binomial and Stirling sweeps.
- From `go/`, `go test ./... -run 'Test(FreshPointsReplayEqualsOracle|TypedErrorsMatchExactlyOneSentinel|ExportedFunctionsAreTheRustNames|GoOverflowLimitsEqualRustLimits|GoPartitionLimitsEqualExactLimits|GoHasNoCgoAndNoDependency|GoArgumentOrderEqualsRust)$' -count=1`: passed.
- `PYTHONPATH=python RICEMATH_SEQUENCES_LIB=target/release/libricemath_sequences_capi.so python3 -m pytest -c /dev/null -q -p no:cacheprovider --durations=0 python/tests/test_sverif_fresh.py` (resolve the library variable relative to the checkout before running): 24 passed. The earlier `mw-test python/tests/test_sverif_fresh.py` collected zero tests and exited 1; it is not evidence of success.
- `python3 -I tools/check_specs.py`, `python3 -I tools/check_fixtures.py`, `python3 -I tools/lint/check_fn_docs.py` and `python3 -I tools/lint/check_lints.py`: passed. The current checkout has 13 specs / 47 implemented functions, matching fixture hashes and 1 existing lint baseline exception.

The table retains earlier evidence for statements outside the open-finding recheck. Historical gate and mutation totals are not new runs on this checkout. The 2027-01-01 sample below independently reruns five representative mutation probes.

| Statement | Result | Evidence / limit |
|---|---|---|
| D1.1 | yes | `python3 -I tools/check_specs.py`: 13 specs, 47 functions, 47 implemented, all consistent on this base; the original 11-module, 38-function assessment remains the scope of this report. |
| D1.2 | yes | Same `check_specs.py` run. |
| D1.3 | yes | Same `check_specs.py` run. |
| D1.4 | yes | Same `check_specs.py` run. |
| D1.5 | yes | Same `check_specs.py` run. |
| D1.6 | yes | Same `check_specs.py` run. |
| D1.7 | yes | Same `check_specs.py` run. |
| D1.8 | yes | Same `check_specs.py` run. |
| D1.9 | yes | Same `check_specs.py` run. |
| D1.10 | yes | Recheck 2: each `pub fn` of src/*.rs joined to one line (`mut` binding removed) and the `signatures:` blocks of spec/*.yaml, both sorted: `diff` gives no difference, 38 signatures on each side. |
| D1.11 | yes | Read `src/lib.rs:75`: Error, Uint and the 38 root function exports. |
| D1.12 | yes | Recheck 2: compile-fail probe in a scratch crate under target/ that depends on the crate by path: `impl Uint for W` (W derives every supertrait) fails with E0277 "the trait bound `W: ...sealed::Sealed` is not satisfied"; naming the `Sealed` path fails with E0603 "module `uint` is private". src/uint.rs:7-10 implements Sealed for u64 and u128 only. |
| D1.13 | yes | `sverif::fresh_width_boundary_neighbours` and `sverif::property_type_independence` exercise both widths. The seven families that had only Overflow rows (F3) have no fresh success point: see F3, closed. |
| D1.14 | yes | Spec signatures and `tests/sverif.rs` adapters use Uint, u64 and i128 as specified. |
| D1.15 | no | The original exclusion statement is no longer true on this expanded base: src/named.rs provides Motzkin, Schroeder, zigzag, Bernoulli and Genocchi functions, and src/prime_count.rs provides prime_count. These later additions are outside the original assessment slice; F5 records criterion drift, not a numerical defect. |
| D1.16 | yes | Recheck 2: upstream call with sympy 1.14.0 (the version of the fixture header): `sympy.ntheory.__all__` has 73 names and contains totient, mobius, divisor_count, divisor_sigma, nextprime, prevprime, isprime, prime (primepi present and excluded); `sympy.functions.combinatorial.numbers` has fibonacci, lucas, catalan, bell, stirling, subfactorial, partition. Every other upstream function is out of scope by this statement. |
| D1.17 | yes | `rg -n "todo!\|unimplemented!\|panic!" src/`: no matches (exit 1). |
| D1.18 | yes | Same `check_specs.py` run. |
| D1.19 | yes | Read `src/error.rs`: the three variants, non_exhaustive, Display and core::error::Error. |
| D1.20 | no | Cargo.toml now has the approved num_core dependency, patched to vendor/generated/num-core; AGENTS.md 1.5 permits that shared crate. Thus the old no-dependency statement is false. std default, conditional no_std, publish = false and forbidden unsafe remain visible in Cargo.toml and src/lib.rs. F5 records criterion drift. |
| D1.21 | yes | Recheck 2: `grep -rnE '\balloc\b\|Vec<\|Box<\|vec!' src` outside comments: no match; the gate builds `--no-default-features --target thumbv7em-none-eabihf` (tools/gate.sh:212-213). |
| D1.22 | yes | Historical gate evidence retained from the prior report; no new full gate was run in this recheck because the session instructions reserve it for factory validation. This row does not certify the current head. |
| D2.1 | yes | The fixture holds every Ok index 0..=186 for fibonacci and lucas (`fixture_exhausts_successes`); `sverif::fresh_fibonacci_family` replays the fresh Overflow rows; `sverif::property_fibonacci_lucas` checks identities on every index. No non-fixture success index exists. |
| D2.2 | yes | `sverif::fresh_fibonacci_family` (fibonacci_index 6 rows, fibonacci_into 6 Ok rows) and `sverif::property_fibonacci_lucas` (smallest-index rule for F(1)=F(2)=1). |
| D2.3 | yes | Recheck 2: fix row R2-2: 29 fresh binomial rows; `sverif::fresh_sample_sizes` asserts at least 20 distinct pairs absent from the fixture, and `sverif::fresh_combinatorial_and_elementary` replays them. |
| D2.4 | yes | catalan and bell are exhausted by the fixture (no fresh success exists); stirling1 5 and stirling2 5 fresh Ok rows pass in `sverif::fresh_combinatorial_and_elementary`; `sverif::property_combinatorial_rows` checks the identities. |
| D2.5 | yes | `sverif::property_stirling_rows` covers k = 0, k > n and (0,0). |
| D2.6 | yes | factorial, double_factorial and subfactorial Ok inputs are exhausted by the fixture; fresh Overflow rows replay; `sverif::property_factorial_identities` checks the recurrences. |
| D2.7 | yes | 6 fresh rows each for polygonal and pyramidal pass (`sverif::fresh_combinatorial_and_elementary`). |
| D2.8 | yes | 6 fresh polygonal_index rows pass; `sverif::property_polygonal_membership` checks members and gaps. |
| D2.9 | yes | 6 fresh rows each for partitions_into and distinct_partitions_into pass (`sverif::fresh_partitions_primes_arithmetic`). |
| D2.10 | yes | `sverif::property_thousand_boundary_primality_points`: 250 distinct fresh points at each of four boundaries plus base-2 pseudoprimes, against a test-local Miller-Rabin oracle (not sympy). |
| D2.11 | yes | 6 fresh next_prime and 6 prev_prime rows pass. |
| D2.12 | yes | 6 fresh primes_into and 6 nth_prime rows pass. |
| D2.13 | yes | 6 fresh rows each for totient, mobius, divisor_count, divisor_sigma, omega, big_omega pass. |
| D2.14 | yes | `sverif::property_arithmetic_identities`. |
| D2.15 | yes | 6 fresh binomial_transform and inverse rows pass (`sverif::fresh_transforms_and_recurrences`). |
| D2.16 | yes | 6 fresh mobius_transform and inverse rows pass. |
| D2.17 | yes | 6 fresh euler_transform and inverse rows pass. |
| D2.18 | yes | Recheck 2: fix row R2-2: `sverif::fresh_sample_sizes` asserts a berlekamp_massey row with a prime p above 2^63; 9 fresh rows (p from 3 to above 2^63) replay. |
| D2.19 | yes | 6 fresh linear_recurrence_nth rows pass. |
| D2.20 | yes | Recheck 2: fix row R2-2: `sverif::fresh_sample_sizes` asserts linear_recurrence_nth_mod rows with a non-prime p and with n above 2^63; 9 fresh rows replay. |
| D2.21 | yes | 6 fresh guess_linear_recurrence rows pass. |
| D2.22 | yes | `sverif::property_guess_rejects_unexplained_terminal_term`. |
| D2.23 | yes | All fresh replay adapters compare exact output text with O and, where present, X. |
| D3.1 | yes | `sverif::fibonacci_limits_and_into` and `capi/tests/replay.rs::c_overflow_limits_equal_rust_limits` (Lucas limit found from core, both sides checked). |
| D3.2 | yes | dod.md names 94 u64 and 187 u128 as Ok and 95 and 188 as first Overflow; `sverif::fibonacci_limits_and_into` proves it. Closed by fix row 3. |
| D3.3 | yes | `sverif::fibonacci_limits_and_into`: 0, 1 and u128::MAX handled. |
| D3.4 | yes | `sverif::combinatorial_and_polygonal_argument_errors` passes. |
| D3.5 | yes | `c_overflow_limits_equal_rust_limits`: the catalan limit through C equals the Rust limit. |
| D3.6 | yes | Recheck 2: `sverif::binomial_has_no_spurious_overflow`: a test-local Pascal triangle in checked u128 for 0 <= k <= n <= 140; every value that fits u64 or u128 is returned, every other is Overflow; C(67,33) u64 and C(130,65) u128 are Ok. |
| D3.7 | yes | `sverif::combinatorial_and_polygonal_argument_errors` passes. |
| D3.8 | yes | Same test. |
| D3.9 | yes | `c_overflow_limits_equal_rust_limits`: bell, factorial, double_factorial, subfactorial limits. |
| D3.10 | yes | `capi/tests/replay.rs::c_partition_limits_equal_rust_limits`: both partition prefix limits equal the Rust limits. |
| D3.11 | yes | `sverif::primes_and_arithmetic_edges` passes. |
| D3.12 | yes | Same test. |
| D3.13 | yes | Same test. |
| D3.14 | yes | Same test. |
| D3.15 | yes | Recheck 2: fix row R2-2: fresh primes_into row of 100000 terms (oracle list) replays (`sverif::fresh_sample_sizes`, `sverif::fresh_partitions_primes_arithmetic`); the empty slice is in `sverif::primes_and_arithmetic_edges`. |
| D3.16 | yes | `sverif::primes_and_arithmetic_edges` passes. |
| D3.17 | yes | Recheck 2: `sverif::arithmetic_at_the_top_of_u64`: u64::MAX (test-local trial division), the largest prime below 2^64 and the largest prime square below 2^64 (test-local `prime_oracle`); totient, mobius, divisor_count, divisor_sigma, omega, big_omega equal the values from the factorization. |
| D3.18 | yes | Recheck 2: `sverif::arithmetic_at_the_top_of_u64`: sigma_k(2) = 1 + 2^k is Ok for k = 63 in u64 and k = 64, 127 in u128; Overflow for k = 64 in u64 and k = 128 in u128; sigma_1 of the three top values is Overflow in u64 exactly when the u128 sum is above u64::MAX. |
| D3.19 | yes | `sverif::transform_argument_errors`: lengths 128 and 129 checked. |
| D3.20 | yes | Recheck 2: fix row R2-3: `sverif::empty_input_of_every_transform_is_ok` (all four transforms and both Euler transforms) and `sverif::transform_out_length_boundary`. |
| D3.21 | yes | src/transform.rs names the checked order and `sverif::fixture_has_rule_overflow_where_exact_value_fits` gives the ORA row for the transforms. src/euler_transform.rs now names the order of the checked steps in the docs of both functions ("Checked steps, in this order": the `out` length, the `work` length, then each checked product, sum, difference and negation in loop order); read against the function bodies, src/euler_transform.rs `euler_transform` and `inverse_euler_transform`. |
| D3.22 | yes | Recheck 2: fix row R2-3: `sverif::euler_out_and_work_length_permutations`: every out and work length from 0 to n + 1 for both Euler transforms. |
| D3.23 | yes | Recheck 2: fix row R2-3: `sverif::berlekamp_massey_boundary_lengths` (n = 0 to 4, every out and work length) and `sverif::error_order_for_each_invalid_pair`. |
| D3.24 | yes | Recheck 2: `sverif::berlekamp_massey_at_small_and_largest_prime`: p = 2, p = 3 and the largest prime below 2^64 (test-local `prime_oracle`) give length 2 and the generating coefficients; fresh rows with p above 2^63 replay (D2.18). |
| D3.25 | yes | Recheck 2: fix row R2-3: `sverif::berlekamp_massey_boundary_lengths` (n = 0, all-zero input, out n and work 2 n + 2). |
| D3.26 | yes | `sverif::recurrence_argument_errors` passes. |
| D3.27 | yes | Same test. |
| D3.28 | yes | `sverif::doubling_recurrence_overflow_boundary`: n=126 succeeds; n=128 overflows; n=127 is not separately asserted. |
| D3.29 | yes | Recheck 2: fix row R2-3: `sverif::guess_buffer_sizes` (n = 0 to 4, out n and work 5 n + 2) and `sverif::property_recurrence_inference_and_consistency`. |
| D3.30 | yes | Recheck 2: `sverif::error_order_for_each_invalid_pair`: four terms ending at i128::MAX give Overflow (no Some); `sverif::property_guess_rejects_unexplained_terminal_term`. |
| D3.31 | yes | `sverif::error_variants_reachable` checks all three variants. |
| D3.32 | yes | Recheck 2: fix row R2-3: `sverif::error_order_for_each_invalid_pair`: each pair of invalid arguments of berlekamp_massey, transforms, guess and recurrences; InvalidInput before Overflow on every family. |
| D3.33 | yes | Each of the 13 functions with a slice output has a "Buffer state after an error" statement in its docs: `fibonacci_into`, `partitions_into`, `distinct_partitions_into`, the four transforms, `berlekamp_massey`, `guess_linear_recurrence`, `linear_recurrence_nth`, `linear_recurrence_nth_mod` (contents unspecified; read only after `Ok`), `euler_transform` and `inverse_euler_transform` (unchanged after `InvalidInput`; first `len` entries unspecified after `Overflow`, the rest unchanged; read against the bodies), and `primes_into` (returns no error). Read by `rg -n "Buffer state after an error" src/*.rs`. |
| D4.1 | yes | `sverif::property_fibonacci_lucas`. |
| D4.2 | yes | `sverif::property_combinatorial_rows`. |
| D4.3 | yes | Same test. |
| D4.4 | yes | `sverif::property_stirling_rows`. |
| D4.5 | yes | Same test. |
| D4.6 | yes | `sverif::property_factorial_identities`. |
| D4.7 | yes | `sverif::property_polygonal_membership`. |
| D4.8 | yes | F1 closed: dod.md now states the smallest-index rule and index(1) = Some(1). `sverif::property_fibonacci_lucas` and `tests/fibonacci.rs::types_and_forms_agree` prove it. |
| D4.9 | yes | `sverif::property_partition_identities`. |
| D4.10 | yes | `sverif::property_prime_and_arithmetic_identities`. |
| D4.11 | yes | `sverif::property_arithmetic_identities` and `sverif::property_arithmetic_multiplicativity`. |
| D4.12 | yes | Same tests. |
| D4.13 | yes | Same tests. |
| D4.14 | yes | `sverif::property_transform_round_trips_and_linearity`. |
| D4.15 | yes | Same test. |
| D4.16 | yes | Same test. |
| D4.17 | yes | Same test. |
| D4.18 | yes | Same test. |
| D4.19 | yes | `sverif::property_recurrence_inference_and_consistency`. |
| D4.20 | yes | Same test. |
| D4.21 | yes | Same test. |
| D4.22 | yes | Same test. |
| D4.23 | yes | `sverif::property_monotonic_growth_to_overflow`. |
| D4.24 | yes | `sverif::property_type_independence`. |
| D4.25 | yes | `replay_fresh` repeats every fresh call, including its error result. |
| D5.1 | yes | `capi/tests/replay.rs::header_names_equal_rust_names`: the `rm_sequences_<name>` functions of capi/include/ricemath_sequences.h that end with a detail pointer (38) and the 38 function names of the `pub use` lines of src/lib.rs, each sorted, are equal. The header has three more functions outside the 38: `rm_sequences_error_kind`, `rm_sequences_error_kind_name`, `rm_sequences_version`. |
| D5.2 | yes | `capi/tests/replay.rs::core_variants_map_and_no_replay_reaches_five_or_six`: InvalidInput gives 1 (plus 256 times the position), Overflow 2, NoValue 3, and `rm_sequences_error_kind_name` gives ok, invalid_input, overflow, no_value, null_pointer, panic, unknown_error for 0 to 6. Kinds 1 to 4 are reached by calls (`every_function_has_rows_and_kinds_one_to_four_are_reached`). Codes 5 and 6 cannot occur through a public call, so no test reaches them: 6 is the `_` arm of `fault_of` in capi/src/lib.rs, and the core `Error` has only the three variants InvalidInput, Overflow and NoValue, all mapped (a new variant needs a change in src/error.rs); 5 needs a panic in the core under `catch_unwind`, and no fixture call returns 5 or 6 (same test). The panic-to-5 path is proved by the unit test `panic_becomes_stateless_fault` in capi/src/lib.rs. |
| D5.3 | yes | `capi/tests/replay.rs::every_null_pointer_position_returns_null_pointer_status`: for each of the 38 functions and each pointer parameter of the header (read from the header), a call with only that pointer null returns NULL_POINTER 4 plus 256 times its one-based position, the detail has that code and the parameter name, and a null detail pointer gives the same code; with all pointers valid no call returns 4, 5 or 6. No crash. A panic is caught by `std::panic::catch_unwind` in `run` (capi/src/lib.rs) and returned as PANIC 5. |
| D5.4 | yes | `capi/tests/replay.rs::detail_for_invalid_input_and_overflow`: totient(0) gives 1 + 256 with field `n` and a reason; factorial(100) in u64 gives 2 with a reason. The header and `Fault::detail` say the core variants have no numeric fields, so `set` is 0 and EXPECTED, FOUND, INDEX are not set; the test checks this. |
| D5.5 | yes | `capi/tests/replay.rs::wide_integers_round_trip`: i128 values 0, 1, 2^64, 2^127 - 1, -2^127 cross `rm_sequences_binomial_transform` unchanged, and u128 values 0, 1, 2^64, 2^127 - 1, 2^128 - 1 and a Fibonacci value cross `rm_sequences_fibonacci_index` with the core result. The header defines `rm_sequences_u128` and `rm_sequences_i128` as typedefs of the native `__int128` types (accepted design); the criterion text of D5.5 in dod.md now states that form, and the test round-trips the values. |
| D5.6 | yes | `capi/tests/replay.rs::fixture_replay`: every fixture row through the C function gives the core result, bit for bit (output bits, code and field); `four_threads_match_serial` repeats it on four threads; the C99 smoke test in tools/gate.sh calls the library from C. |
| D5.7 | yes | `capi/tests/replay.rs::fresh_points_through_c_equal_oracle`: every fresh row through the C function equals the O column (and X when given) or its error kind; O above the C output type gives Overflow (status 2). Not callable through C: 3 fibonacci_index rows whose argument is above u64 (the C parameter is u64). |
| D5.8 | yes | Fix row R3-2: `wasm/tests/fresh-replay.mjs` (`checkNames`, run by `wasm/tests/replay.mjs` in the gate) asserts that the 38 wasm `functionNames`, the `Functions` members of `wasm/js/sequences.d.ts` and the runtime members equal the 38 `pub fn` names of src/*.rs. |
| D5.9 | yes | Fix row R3-2: `fresh-replay.mjs` (`checkStatus`) maps each of the 8 `STATUS` values through `rm_sequences_wasm_status_name` to its name (ok, invalid_input, overflow, no_value, null_pointer, panic, unknown_error, bad_call). |
| D5.10 | yes | Fix row R3-2: `fresh-replay.mjs` replays 50 fresh u64 arguments and 4 fresh u128 arguments above 2^53 (rows of `fresh_points.tsv`, results equal the oracle), and `checkWide` passes computed u64 and i128 values above 2^53 (to ±2^127) and u128 Fibonacci numbers through wasm with the identity results of the Rust functions. The `.d.ts` names are compared as in D5.8. |
| D5.11 | yes | Fix row R3-2: `fresh-replay.mjs` (`replayFresh`) reads all 272 rows of tests/sverif/generated/fresh_points.tsv; each wasm result equals the O column (and X when present) or the error kind, with the rules of `sverif::replay_fresh` and the u64 result limit of the wasm ABI. |
| D5.12 | yes | Fix row R3-3: `go/sverif_fresh_test.go::TestExportedFunctionsAreTheRustNames` parses the non-test files of go/ and counts 38 exported functions; their snake-case names equal the 38 function exports of src/lib.rs. |
| D5.13 | yes | Fix row R3-3: `go/sverif_fresh_test.go::TestTypedErrorsMatchExactlyOneSentinel`: each typed error (`InvalidInputError`, `OverflowError`, `NoValueError`, and errors returned by `Factorial` and `Totient`) satisfies `errors.Is` for exactly one of the three sentinels, its own. |
| D5.14 | yes | Fix row R3-3: `go/sverif_fresh_test.go::TestGoHasNoCgoAndNoDependency`: no file of go/ imports `C` or a module outside the standard library, and go.mod has no require line; `tools/gate.sh` runs `go build ./...` and the CGO_ENABLED=0 cross builds. |
| D5.15 | yes | Fix row R3-3: `go/sverif_fresh_test.go::TestFreshPointsReplayEqualsOracle` runs every Go module replay on tests/sverif/generated/fresh_points.tsv: each row equals O (and X when given) or its error kind, an O above the Go output type is Overflow, and each of the 38 functions replays all its fresh rows. Limits: `go/sverif_fresh_test.go::TestGoOverflowLimitsEqualRustLimits` (see D5.20). |
| D5.16 | yes | Recheck 2 (repeat): the names of `__all__` in python/pyrmathsequences/__init__.py without the dunder and error-class entries (38), the `def` names of python/pyrmathsequences/__init__.pyi (38), and the 38 function names of the `pub use` lines of src/lib.rs:78-92, each sorted: `diff` gives no difference for both pairs. |
| D5.17 | yes | Fix row R3-4: `python/tests/test_sverif_fresh.py::test_codes_4_5_6_raise_a_sequences_error` passes codes 4, 5 and 6 through `_errors.check` with the C kind function: each raises `NullPointerError`, `PanicError` or `UnknownError`, each a subclass of `SequencesError` and none of the three kind 1 to 3 classes. `test_every_kind_has_a_class` checks that kinds 1 to 6 all have a class and that 1, 2, 3 give `InvalidInputError` (a ValueError), `SequencesOverflowError`, `NoValueError`. |
| D5.18 | yes | Fix row R3-4: `python/tests/test_sverif_fresh.py::test_int_out_of_range_raises_overflow_error` passes 2^64 and -1 to u64 slots, 2^128 and -1 to a u128 slot, 2^127 and -2^127-1 to an i128 list, and a negative u64: each raises the Python `OverflowError` of `_encode`, not a wrap and not a C error. `test_ints_at_the_edge_of_each_c_type_pass_without_loss` passes 2^64-1, 2^128-1, 2^127-1 and -2^127 and gets the unwrapped answers. |
| D5.19 | yes | Fix row R3-4: `python/tests/test_sverif_fresh.py::test_fresh_rows_replay_through_python` reads the 272 rows of tests/sverif/generated/fresh_points.tsv through `pyrmathsequences` (all 38 functions). 193 rows equal the O column exactly (value and type); the 59 error rows raise the class of their error kind; the 20 other rows hold an integer of 2^64 or more and raise `SequencesOverflowError`, because the C library holds u64 where the core holds u128. `test_fresh_replay_detects_a_changed_value_and_kind` shows that a changed value or kind gives a difference. |
| D5.20 | SKIPPED | Partial evidence only; F2 stays open. C: the seven scalar families and both partition prefixes pass (`replay::c_overflow_limits_equal_rust_limits`, `replay::c_partition_limits_equal_rust_limits`); those tests do not sweep binomial or Stirling boundaries. wasm (u64 ABI): yes for D3.1, D3.9, D3.10 and catalan and bell of D3.5 (fix row R3-2: `fresh-replay.mjs` `checkBoundaries` finds each limit with BigInt recurrences; the last n gives the exact value and n + 1 gives Overflow); binomial, stirling2 and stirling1 of D3.5 are swept on wasm too (fix row R4-2: `fresh-replay.mjs` `checkBoundaries` finds the largest n whose whole row fits u64 with BigInt recurrences, checks every k of that row, and checks that the peak entry of row n + 1 gives Overflow). Go: partial (fix row R3-3: `go/sverif_fresh_test.go::TestGoOverflowLimitsEqualRustLimits` finds the first Overflow index of fibonacci, lucas, catalan, bell, factorial, double_factorial and subfactorial in u64 and u128 and checks it against every one-argument row of values.tsv and the fresh TSV, which Rust replays with the same type rule, including the rows at limit-1 and limit; `go/sverif_fresh_test.go::TestGoPartitionLimitsEqualExactLimits` checks both partition prefix limits against exact math/big counts). Python: partial (fix row R4-1: `python/tests/test_sverif_fresh.py::test_python_overflow_limit_equals_exact_limit` finds the last n without overflow of fibonacci, lucas, catalan, bell, factorial, double_factorial and subfactorial by bisection, checks it against an exact recurrence and checks that n + 1 raises the overflow error). |
| D5.21 | yes | Recheck: the C replay, wasm script, focused Go tests and 24 Python checks above pass. F2: C: yes (`capi/tests/replay.rs::c_argument_order_equals_spec_signatures`: for each of the 38 functions the C names, without the `_len` lengths and detail, are the names of the spec signature in the Rust order, then only the C outputs out, found, written; the null test also checks each pointer position). wasm: yes (fix row R3-2: `fresh-replay.mjs` `checkNames` asserts that the parameter names and order of each `.d.ts` member equal those of the `pub fn` of src/). Go: partial (fix row R3-3: `go/sverif_fresh_test.go::TestGoArgumentOrderEqualsRust`: the parameter names of each of the 38 Go functions equal the Rust argument names of src/*.rs in the Rust order). Python: stub checked in recheck 3 (`sverif::python_stub_parameters_follow_rust_order`: the 38 `def` lines of python/pyrmathsequences/__init__.pyi have parameter names that are, in order, a subsequence of the Rust parameter names; out and length arguments are not Python parameters). Python runtime: yes (fix row R4-1: `python/tests/test_sverif_fresh.py::test_runtime_parameter_names_equal_rust_names_in_rust_order` reads `inspect.signature` of the 43 functions and compares the names with the Rust names in the Rust order). |
| D5.22 | yes | Only the four surfaces named in dod.md are assessed; absent chains are excluded as requested. |
| D6.1 | yes | `python3 -I tools/lint/check_fn_docs.py`: required function sections present; the gate runs cargo doc. |
| D6.2 | yes | Read the `# Errors` section of each of the 38 `pub fn` docs (src/arithmetic.rs, berlekamp_massey.rs, combinatorial.rs, elementary.rs, euler_transform.rs, fibonacci.rs, guess.rs, linear_recurrence.rs, partitions.rs, primes.rs, transform.rs) against the `range_note` of each spec/*.yaml: each names the same error kinds and argument names. Where there is more than one check, the docs give the spec order (for example src/transform.rs:167-169 `a` then `out` then Overflow; src/linear_recurrence.rs:187-188 and 266-268 "in that order"; src/euler_transform.rs `out` then `work`, then the numbered checked steps). `is_prime`, `fibonacci_index` and `primes_into` return no `Result`. |
| D6.3 | yes | Every spec/*.yaml citation has locator "missing" or "route X values only" (no source text read). Each module header names its spec file and keeps a "Method" block (src/arithmetic.rs:33, berlekamp_massey.rs:29, combinatorial.rs:30, elementary.rs:30, euler_transform.rs:31, guess.rs:31, linear_recurrence.rs:33, partitions.rs:29, primes.rs:31, transform.rs:33; fibonacci.rs:7). A search of src/ for `p.`, `pp.`, page, Theorem, Section, Chapter and `§` finds no locator, so no doc gives a locator that the spec does not have. |
| D6.4 | yes | The gate ran 40 doctests, with examples for all 38 functions plus two crate examples. |
| D6.5 | yes | `rg -c "not applicable; exact integer" src/*.rs` matches each of the 11 modules with a public function (src/arithmetic.rs, berlekamp_massey.rs, combinatorial.rs, elementary.rs, euler_transform.rs, fibonacci.rs, guess.rs, linear_recurrence.rs, partitions.rs, primes.rs, transform.rs; line 3 of each: "Floating-point accuracy (D45): not applicable; exact integer arithmetic."). src/arith.rs, error.rs, uint.rs and lib.rs have no public function. Generic docs use `T: Uint` (src/fibonacci.rs). |
| D6.6 | yes | F1 closed: dod.md now has the descriptive-locator exception. `grep -n 'locator' spec/*.yaml`: each `read: none` citation has `missing` or a descriptive route (spec/linear_recurrence.yaml "route X values only"), no page number. |
| D6.7 | yes | `rg -n "A[0-9]{6}" src`: 47 lines; every one of them contains "OEIS" or "reference" (an inverted case-free search for both words leaves none), so each A-number is named as an OEIS reference (for example src/partitions.rs:7 "A-numbers only; no OEIS data is used"). The 10-comment sample read is replaced by this full scan. |
| D6.8 | yes | Read PROVENANCE.md: sympy, stdlib, OEIS reference policy, Massey, Fiduccia and math-prime-util are listed. |
| D6.9 | yes | `rg -n` for each of "/home/", "/Users/", "/tmp/", "dev-001" and "task/" over src and docs/*.md: no match. |
| D6.10 | yes | For each of docs/c-api.md, wasm.md, go.md, python.md, every one of the 38 `pub fn` names of src/ is found as a word (0 missing in each file). |
| D7.1 | yes | `sverif::oracle_does_not_call_the_crate`. |
| D7.2 | yes | `python3 -I tools/check_fixtures.py`: 3 files match MANIFEST. |
| D7.3 | yes | `sverif::fixture_header_names_versions` and the values.tsv header. |
| D7.4 | yes | `sverif::no_tolerance_no_allow_and_ignore_has_reason` scans tests/ for tolerance words. |
| D7.5 | yes | Same test, plus `python3 -I tools/lint/check_lints.py`: ok, 1 baseline exception on this base (src/number.rs); this recheck adds none. |
| D7.6 | yes | `sverif::fixture_rows_have_o_and_x_or_a_reason`: every row has 5 non-empty columns; value rows have o; error rows have o = x = - with the error as reason; x equals o where present. Value rows with x = - follow the header rule "route X (sympy) where it has the function, else -" and the generator rule `pick` (tools/oracle/gen_fixtures.py:62, sympy only on small rows: stirling1, stirling2, guess). Overflow rows follow header line 4. |
| D7.7 | yes | F1 closed: dod.md now has the infallible-function exception for is_prime and primes_into; the other functions are covered as in recheck 1. |
| D7.8 | yes | `sverif::fixture_has_rule_overflow_where_exact_value_fits`: an inverse_binomial_transform Overflow row whose checked difference table fits i128, and a linear_recurrence_nth [2,-1] Overflow row whose exact value init0 + n(init1 - init0) fits i128; the crate gives Overflow on both. |
| D7.9 | yes | Recheck: five representative probes were caught with `cargo mutants --no-config -f src/arith.rs -F 'replace (isqrt -> u128 with 0|\* with \+ in mul_mod|% with / in mul_mod|checked_mul_div -> Option<u128> with None|is_prime -> bool with true)' -j 2 --jobserver-tasks 2 --timeout 20 --build-timeout 120 --output target/sverif-recheck-isolated -- --offline --locked -j 2 --lib arith::tests:: -- --skip factorization` (run with `nice -n 10`): 5 tested, 5 caught, exit 0. An earlier sample including factorization gave 3 caught and 2 timeouts (exit 3), so it is not counted as five assertion failures. The successful isolated sample skips factorization to avoid its induced loops; it does not weaken any project check. Historical full run: SEQ-SVERIF-FIX-R3-6: `cargo mutants -f src/arith.rs -F 'gcd|mul_mod|pow_mod|checked_mul_div|is_prime|isqrt' -- --offline --lib arith::` made 53 mutants: 42 caught, 6 timeouts (an endless loop, so the run fails), 5 missed. Five probes, each failed by a unit test: `replace isqrt -> u128 with 0` (`gcd_and_isqrt`), `replace * with + in mul_mod` (`modular_power`), `replace % with / in mul_mod` (`modular_power`), `replace checked_mul_div -> Option<u128> with None` (`mul_div_is_exact_without_a_spurious_overflow`), `replace is_prime -> bool with true` (`primality_of_small_and_large_numbers`). The 5 missed mutants are equivalent: `>` to `>=` in the gcd loop guard (a step with `b == a` is harmless) and four in the `n < 49 * 49` shortcut of is_prime (the strong test gives the same answer below 2401). Test: `sverif::arith_probe_rows_are_yes`. |
| D7.10 | yes | `sverif::module_test_files_name_their_functions`: each src/<m>.rs with a `pub fn` has tests/<m>.rs naming all its functions (38 in all), and every test name is lower snake case with at least two words. |
| D7.11 | yes | SEQ-SVERIF-FIX-R3-6: the unit tests of src/arith.rs compare gcd, isqrt, mul_mod, pow_mod, checked_mul_div, is_prime and factor with test-local independent computations (Euclid division, bisection, double-and-add, repeated multiplication, trial division, Lucas-Lehmer for the Mersenne numbers); no expected value is a typed constant. Command: `cargo test --offline --lib arith::`. |
| D7.12 | yes | `sverif::doc_examples_each_test_asserts`. |

## Findings and tools

F1 — closed. Fix row SEQ-SVERIF-FIX-R2-1 corrected the three criteria in docs/sverif/dod.md: D4.8 states the smallest-index rule and index(1) = Some(1); D6.6 has the descriptive-locator exception; D7.7 has the infallible-function exception for is_prime and primes_into. D4.8, D6.6 and D7.7 are yes. (D3.2 is closed: fix row 3 corrected it and `sverif::fibonacci_limits_and_into` passes.) The code was right; only the criterion text changed. No ignored test.

F2 — open (grade B). The repair witnesses now pass: D5.5 matches the accepted native `__int128` header typedefs and `wide_integers_round_trip`; D5.21's C, wasm, Go, Python stub and Python runtime checks pass. The added wasm binomial/Stirling sweeps also pass. However D5.20 requires all four surfaces to agree at D3.1, D3.5, D3.9 and D3.10. Reading `capi/tests/replay.rs::c_overflow_limits_equal_rust_limits` shows only seven one-argument families; `go/sverif_fresh_test.go::overflowLimits` likewise enumerates only those seven. Neither named sweep checks binomial, stirling1 or stirling2. `python/tests/test_sverif_fresh.py::test_python_overflow_limit_equals_exact_limit` likewise covers only those seven families, not the two-argument families or either partition prefix. Their successful fixture/fresh replays do not establish a boundary sweep. D5.20 is therefore SKIPPED for the remaining coverage, not yes. This is an evidence gap, not a demonstrated numerical failure or a source-licence limit. Follow-up scope is in followups.md. No ignored witness is used.

F3 — closed. Cause of the first finding: the generated sample had zero successful rows for fibonacci, lucas, catalan, bell, factorial, double_factorial and subfactorial. Evidence now: for these seven families the fixture already holds every successful input 0..=max (`fixture_exhausts_successes` in tests/sverif.rs), so no successful input absent from the fixture exists. The other 31 functions have successful fresh rows (`replay_fresh` asserts at least one success or exhaustion). The oracle values of the fixture cover the successes; the fresh rows cover the Overflow side of these families.

F4 — closed. Recheck 2027-01-01: the isolated five-probe command in D7.9 caught all five mutants; the unmutated arithmetic helper command passed 18 tests, with only the explicitly ignored timing benchmark. The 53-mutant total below is historical, not a full rerun. Recheck 3: D6.5 is yes (D45 sentence in each module), D7.9 and D7.11 are yes (SEQ-SVERIF-FIX-R3-6: mutation run and independent references in the unit tests of src/arith.rs, rows above; `sverif::arith_probe_rows_are_yes` passes). No ignored test.

F5 — open (grade B). The original D1.15 exclusions and D1.20 no-dependency rule no longer describe the assigned base. Cargo.toml and AGENTS.md explicitly permit the shared num_core dependency, and the named-number and prime-count expansion is present in src/. These are accepted-design changes rather than demonstrated implementation defects. The old criteria remain unmodified in this recheck and are marked no. A documentation follow-up must reconcile them with the authorized design before they can truthfully become yes.

Gate: the earlier report recorded a successful full gate. This session does not claim to reproduce it: the task's execution rules prohibit a whole-gate run and reserve it for the factory. D1.22 retains that historical evidence only. Focused commands and their results are listed above; full-head gate validation remains pending factory execution.

SVERIF: B 2027-01-01 680532924ca27aaa43a2f1e38d17e1c4092e9239
