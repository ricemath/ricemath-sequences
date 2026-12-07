# SVERIF verification report

Assessment date: 2026-12-06 (recheck 1 after fix rows 1 to 4). Base: `8be12264eb024da79a90be3e917d8f05b661c00c`. Grade **B**: a set of unchecked statements (F2) stays open; the three criterion discrepancies of F1 are closed by fix row SEQ-SVERIF-FIX-R2-1. No C, D or F numerical finding was demonstrated. No protected implementation was changed. This is a finite check, not a proof for every integer in the domain.

<<<<<<< HEAD
Evidence abbreviations: `sverif::` names a test in `tests/sverif.rs`. The retained generator `tools/sverif/fresh_points.py` produced 248 rows over 38 functions (mpmath 1.3.0 and upstream sympy 1.14.0 in the header). Values were retained, never transcribed. `python3 -I -c 'import mpmath'` works, so no tool is missing for the oracle. Recheck run: `cargo test --offline --test sverif` gives 37 passed, 0 failed, 0 ignored (1.46 s, after fix row R2-5). `cargo test --offline --manifest-path capi/Cargo.toml --test replay` gives 6 passed, 0 failed. The ignored-test list is empty, so no open finding has an ignored witness: all open findings are criterion defects or unchecked statements, not failing code.
=======
Evidence abbreviations: `sverif::` names a test in `tests/sverif.rs`. The retained generator `tools/sverif/fresh_points.py` produced 248 rows over 38 functions (mpmath 1.3.0 and upstream sympy 1.14.0 in the header). Values were retained, never transcribed. `python3 -I -c 'import mpmath'` works, so no tool is missing for the oracle. Recheck run: `cargo test --offline --test sverif` gives 34 passed, 0 failed, 0 ignored (0.84 s). `cargo test --offline --manifest-path capi/Cargo.toml --test replay` gives 7 passed, 0 failed (`replay::fresh_points_through_c_equal_oracle`: 169 value rows and 74 error rows of the fresh TSV through C; 3 fibonacci_index rows have an argument above u64 and cannot be called through the u64 C parameter). The ignored-test list is empty, so no open finding has an ignored witness: all open findings are criterion defects or unchecked statements, not failing code.
>>>>>>> origin/dev-001

| Statement | Result | Evidence / limit |
|---|---|---|
| D1.1 | yes | `python3 -I tools/check_specs.py`: 11 specs, 38 functions, 38 implemented, all consistent. |
| D1.2 | yes | Same `check_specs.py` run. |
| D1.3 | yes | Same `check_specs.py` run. |
| D1.4 | yes | Same `check_specs.py` run. |
| D1.5 | yes | Same `check_specs.py` run. |
| D1.6 | yes | Same `check_specs.py` run. |
| D1.7 | yes | Same `check_specs.py` run. |
| D1.8 | yes | Same `check_specs.py` run. |
| D1.9 | yes | Same `check_specs.py` run. |
| D1.10 | SKIPPED | F2: check_specs validates the inventory; the exact signature diff is not done. |
| D1.11 | yes | Read `src/lib.rs:75`: Error, Uint and the 38 root function exports. |
| D1.12 | SKIPPED | F2: Uint is sealed with u64/u128 only; the downstream compile-fail probe is not run. |
| D1.13 | yes | `sverif::fresh_width_boundary_neighbours` and `sverif::property_type_independence` exercise both widths. The seven families that had only Overflow rows (F3) have no fresh success point: see F3, closed. |
| D1.14 | yes | Spec signatures and `tests/sverif.rs` adapters use Uint, u64 and i128 as specified. |
| D1.15 | SKIPPED | F2: no excluded-family API seen in root exports; no complete exclusion search. |
| D1.16 | SKIPPED | F2: the upstream public listing is not obtained (no network; header only records the sympy version). |
| D1.17 | yes | `rg -n "todo!\|unimplemented!\|panic!" src/`: no matches (exit 1). |
| D1.18 | yes | Same `check_specs.py` run. |
| D1.19 | yes | Read `src/error.rs`: the three variants, non_exhaustive, Display and core::error::Error. |
| D1.20 | yes | Read Cargo.toml and src/lib.rs: no dependencies, std default, no_std conditional, publish false, forbid unsafe. |
| D1.21 | SKIPPED | F2: the gate includes the thumb build; a separate allocation audit is not done. |
| D1.22 | yes | `bash tools/gate.sh` exits 0 and its last line is `GATE GREEN` (see the Gate paragraph below). |
| D2.1 | yes | The fixture holds every Ok index 0..=186 for fibonacci and lucas (`fixture_exhausts_successes`); `sverif::fresh_fibonacci_family` replays the fresh Overflow rows; `sverif::property_fibonacci_lucas` checks identities on every index. No non-fixture success index exists. |
| D2.2 | yes | `sverif::fresh_fibonacci_family` (fibonacci_index 6 rows, fibonacci_into 6 Ok rows) and `sverif::property_fibonacci_lucas` (smallest-index rule for F(1)=F(2)=1). |
| D2.3 | SKIPPED | F2: 10 fresh binomial pairs pass, fewer than the 20 specified. |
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
| D2.18 | SKIPPED | F2: 6 fresh berlekamp_massey rows pass; the prime-modulus range below 2^64 is not shown to be sampled. |
| D2.19 | yes | 6 fresh linear_recurrence_nth rows pass. |
| D2.20 | SKIPPED | F2: 6 fresh linear_recurrence_nth_mod rows pass; n near 2^64-1 and non-prime p are not shown to be sampled. |
| D2.21 | yes | 6 fresh guess_linear_recurrence rows pass. |
| D2.22 | yes | `sverif::property_guess_rejects_unexplained_terminal_term`. |
| D2.23 | yes | All fresh replay adapters compare exact output text with O and, where present, X. |
| D3.1 | yes | `sverif::fibonacci_limits_and_into` and `capi/tests/replay.rs::c_overflow_limits_equal_rust_limits` (Lucas limit found from core, both sides checked). |
| D3.2 | yes | dod.md names 94 u64 and 187 u128 as Ok and 95 and 188 as first Overflow; `sverif::fibonacci_limits_and_into` proves it. Closed by fix row 3. |
| D3.3 | yes | `sverif::fibonacci_limits_and_into`: 0, 1 and u128::MAX handled. |
| D3.4 | yes | `sverif::combinatorial_and_polygonal_argument_errors` passes. |
| D3.5 | yes | `c_overflow_limits_equal_rust_limits`: the catalan limit through C equals the Rust limit. |
| D3.6 | SKIPPED | F2: no independent check of this limit is recorded. |
| D3.7 | yes | `sverif::combinatorial_and_polygonal_argument_errors` passes. |
| D3.8 | yes | Same test. |
| D3.9 | yes | `c_overflow_limits_equal_rust_limits`: bell, factorial, double_factorial, subfactorial limits. |
| D3.10 | yes | `capi/tests/replay.rs::c_partition_limits_equal_rust_limits`: both partition prefix limits equal the Rust limits. |
| D3.11 | yes | `sverif::primes_and_arithmetic_edges` passes. |
| D3.12 | yes | Same test. |
| D3.13 | yes | Same test. |
| D3.14 | yes | Same test. |
| D3.15 | SKIPPED | F2: no fresh 100000-term oracle prefix. |
| D3.16 | yes | `sverif::primes_and_arithmetic_edges` passes. |
| D3.17 | SKIPPED | F2: no independent check recorded. |
| D3.18 | SKIPPED | F2: no independent check recorded. |
| D3.19 | yes | `sverif::transform_argument_errors`: lengths 128 and 129 checked. |
| D3.20 | SKIPPED | F2: one empty transform tested; all four empty cases not audited. |
| D3.21 | SKIPPED | F2: no independent check recorded. |
| D3.22 | SKIPPED | F2: short Euler out and inverse work tested; remaining permutations not audited. |
| D3.23 | SKIPPED | F2: invalid BM p, seq, out and work tested; full boundary audit not done. |
| D3.24 | SKIPPED | F2: no independent check recorded. |
| D3.25 | SKIPPED | F2: no independent check recorded. |
| D3.26 | yes | `sverif::recurrence_argument_errors` passes. |
| D3.27 | yes | Same test. |
| D3.28 | yes | `sverif::doubling_recurrence_overflow_boundary`: n=126 succeeds; n=128 overflows; n=127 is not separately asserted. |
| D3.29 | SKIPPED | F2: short guess buffers and a None example pass; the full underdetermined family is not proved. |
| D3.30 | SKIPPED | F2: no independent check recorded. |
| D3.31 | yes | `sverif::error_variants_reachable` checks all three variants. |
| D3.32 | SKIPPED | F2: representative precedence passes; not every multi-invalid argument order. |
| D3.33 | SKIPPED | F2: no independent check recorded. |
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
| D5.1 | SKIPPED | F2: `capi/tests/replay.rs::every_function_has_rows_and_kinds_one_to_four_are_reached` shows every function has rows; the header-to-scope inventory is not diffed. |
| D5.2 | SKIPPED | F2: kinds 1 to 4 are reached; codes 5 and 6 are named gaps (`statuses_five_and_six_are_named_gaps`). |
| D5.3 | SKIPPED | F2: null-pointer calls in smoke.c; no exhaustive null positions and no panic containment audit. |
| D5.4 | SKIPPED | F2: no independent check recorded. |
| D5.5 | SKIPPED | F2: no independent check recorded. |
| D5.6 | SKIPPED | F2: C replay compares every fixture call to core; the independent oracle chain is not audited. |
| D5.7 | yes | `capi/tests/replay.rs::fresh_points_through_c_equal_oracle`: every fresh row through the C function equals the O column (and X when given) or its error kind; O above the C output type gives Overflow (status 2). Not callable through C: 3 fibonacci_index rows whose argument is above u64 (the C parameter is u64). |
| D5.8 | SKIPPED | F2: wasm: unchecked. Reason: the wasm replay checks seen.size == functionNames.length; no test compares the 38 names to the Rust names, and this row may change only C tests and docs. |
| D5.9 | SKIPPED | F2: wasm: unchecked. Reason: no node script maps each status value and status name; this row may change only C tests and docs. |
| D5.10 | SKIPPED | F2: wasm: unchecked. Reason: no node script passes u64, u128 and i128 arguments above 2^53, and the `.d.ts` name list is not read against the 38 names. |
| D5.11 | SKIPPED | F2: wasm: unchecked. Reason: the wasm replay reads native fixture bits only; it does not read tests/sverif/generated/fresh_points.tsv, and a node change is outside this row. |
| D5.12 | SKIPPED | F2: Go: unchecked. Reason: no `grep -n '^func [A-Z]' go/*.go` count against the 38 names is recorded. |
| D5.13 | SKIPPED | F2: Go: unchecked. Reason: Go replay maps the three errors; no audit that each typed error satisfies `errors.Is` for exactly one sentinel. |
| D5.14 | SKIPPED | F2: Go: unchecked. Reason: no `go build ./...` alone and no import read for cgo is recorded. |
| D5.15 | SKIPPED | F2: Go: unchecked. Reason: Go replays values.tsv only; it does not read the fresh TSV, and the Go Overflow limits are not compared to the Rust limits. A Go change is outside this row. |
| D5.16 | SKIPPED | F2: Python: unchecked. Reason: replay FUNCTIONS has 38 names; `__all__` and the `.pyi` stub are not compared to the 38 names. |
| D5.17 | SKIPPED | F2: Python: unchecked. Reason: Python tests exercise three error classes; codes 4, 5 and 6 to the base `SequencesError` are not checked. |
| D5.18 | SKIPPED | F2: Python: unchecked. Reason: no script passes ints above u64 and out-of-range ints through `_encode`. |
| D5.19 | SKIPPED | F2: Python: unchecked. Reason: Python replays native fixture records only; it does not read the fresh TSV, and a Python change is outside this row. |
| D5.20 | SKIPPED | F2: C: yes (`replay::c_overflow_limits_equal_rust_limits`, `replay::c_partition_limits_equal_rust_limits`). wasm, Go, Python: unchecked. Reason: no boundary sweep for D3.1, D3.5, D3.9, D3.10 exists on these three surfaces. |
| D5.21 | SKIPPED | F2: C, wasm, Go, Python: unchecked. Reason: no read of argument order and names against the spec signatures is recorded. |
| D5.22 | yes | Only the four surfaces named in dod.md are assessed; absent chains are excluded as requested. |
| D6.1 | yes | `python3 -I tools/lint/check_fn_docs.py`: required function sections present; the gate runs cargo doc. |
| D6.2 | SKIPPED | F2: read src/fibonacci.rs:1-66 (Usage, Errors, Examples sections with range and errors); the other 37 function docs are not read one by one, so range and error order are not confirmed for each. |
| D6.3 | SKIPPED | F2: read src/fibonacci.rs:7 (method named) and spec/fibonacci.yaml:19-23 (locator missing, read none); the other 37 functions are not compared with their spec citations. |
| D6.4 | yes | The gate ran 40 doctests, with examples for all 38 functions plus two crate examples. |
<<<<<<< HEAD
| D6.5 | no | `rg -c "not applicable" src/*.rs` and `rg -c "exact integer" src/*.rs` matches only src/guess.rs: the D45 sentence "not applicable; exact integer" is absent from the other modules. Generic docs use `T: Uint` (src/fibonacci.rs:66). A doc finding; src/ is outside this row. |
| D6.6 | no | F1: criterion defect: spec/linear_recurrence.yaml has locator "route X values only" with read:none, a descriptive route and not an invented page. |
| D6.7 | yes | `rg -n "A[0-9]{6}" src`: 47 lines; every one of them contains "OEIS" or "reference" (an inverted case-free search for both words leaves none), so each A-number is named as an OEIS reference (for example src/partitions.rs:7 "A-numbers only; no OEIS data is used"). The 10-comment sample read is replaced by this full scan. |
=======
| D6.5 | SKIPPED | F2: integer-only scope; per-function Uint wording not audited. |
| D6.6 | yes | F1 closed: dod.md now has the descriptive-locator exception. `grep -n 'locator' spec/*.yaml`: each `read: none` citation has `missing` or a descriptive route (spec/linear_recurrence.yaml "route X values only"), no page number. |
| D6.7 | SKIPPED | F2: no read recorded. |
>>>>>>> origin/dev-001
| D6.8 | yes | Read PROVENANCE.md: sympy, stdlib, OEIS reference policy, Massey, Fiduccia and math-prime-util are listed. |
| D6.9 | yes | `rg -n` for each of "/home/", "/Users/", "/tmp/", "dev-001" and "task/" over src and docs/*.md: no match. |
| D6.10 | yes | For each of docs/c-api.md, wasm.md, go.md, python.md, every one of the 38 `pub fn` names of src/ is found as a word (0 missing in each file). |
| D7.1 | yes | `sverif::oracle_does_not_call_the_crate`. |
| D7.2 | yes | `python3 -I tools/check_fixtures.py`: 3 files match MANIFEST. |
| D7.3 | yes | `sverif::fixture_header_names_versions` and the values.tsv header. |
| D7.4 | yes | `sverif::no_tolerance_no_allow_and_ignore_has_reason` scans tests/ for tolerance words. |
| D7.5 | yes | Same test, plus `python3 -I tools/lint/check_lints.py`: ok, 0 baseline exceptions. |
<<<<<<< HEAD
| D7.6 | yes | `sverif::fixture_rows_have_o_and_x_or_a_reason`: every row has 5 non-empty columns; value rows have o; error rows have o = x = - with the error as reason; x equals o where present. Value rows with x = - follow the header rule "route X (sympy) where it has the function, else -" and the generator rule `pick` (tools/oracle/gen_fixtures.py:62, sympy only on small rows: stirling1, stirling2, guess). Overflow rows follow header line 4. |
| D7.7 | no | F1: criterion defect: is_prime and primes_into are infallible, so an error row per function is inapplicable. |
| D7.8 | yes | `sverif::fixture_has_rule_overflow_where_exact_value_fits`: an inverse_binomial_transform Overflow row whose checked difference table fits i128, and a linear_recurrence_nth [2,-1] Overflow row whose exact value init0 + n(init1 - init0) fits i128; the crate gives Overflow on both. |
=======
| D7.6 | SKIPPED | F2: no column scan recorded. |
| D7.7 | yes | F1 closed: dod.md now has the infallible-function exception for is_prime and primes_into; the other functions are covered as in recheck 1. |
| D7.8 | SKIPPED | F2: no row scan recorded. |
>>>>>>> origin/dev-001
| D7.9 | SKIPPED | F2: cargo-mutants is not run; five fresh mutation probes not made. |
| D7.10 | yes | `sverif::module_test_files_name_their_functions`: each src/<m>.rs with a `pub fn` has tests/<m>.rs naming all its functions (38 in all), and every test name is lower snake case with at least two words. |
| D7.11 | no | Read src/arith.rs:282-363: gcd, isqrt, pow_mod, mul_mod, checked_mul_div and is_prime are checked against typed constants, and factor by multiplying back; none reads an oracle value. A test finding; src/ is outside this row. |
| D7.12 | yes | `sverif::doc_examples_each_test_asserts`. |

## Findings and tools

F1 — closed. Fix row SEQ-SVERIF-FIX-R2-1 corrected the three criteria in docs/sverif/dod.md: D4.8 states the smallest-index rule and index(1) = Some(1); D6.6 has the descriptive-locator exception; D7.7 has the infallible-function exception for is_prime and primes_into. D4.8, D6.6 and D7.7 are yes. (D3.2 is closed: fix row 3 corrected it and `sverif::fibonacci_limits_and_into` passes.) The code was right; only the criterion text changed. No ignored test.

<<<<<<< HEAD
F2 — **B**, open, the statements marked SKIPPED in the table (D1.10, D1.12, D1.15, D1.16, D1.21, D1.22, D2.3, D2.18, D2.20, D3.6, D3.15 and others of D3, D5.1 to D5.21, D6.2, D6.3, D7.9). Fix row R2-5 recorded D6.7, D6.9, D6.10, D7.6, D7.8, D7.10 as yes and D6.5, D7.11 as no (doc and test findings in src/, outside its file set). Closed by this recheck: D1.13, D2.1, D2.2, D2.4 to D2.17, D2.19, D2.21, D2.22, D3.1, D3.5, D3.9, D3.10, D4.1 to D4.7, D4.9 to D4.25, D7.1, D7.12. SKIPPED means unavailable evidence, never success. No tool was missing for the oracle (mpmath imports). Not checkable here: the sympy upstream listing (no network), coverage (llvm-tools missing), mutation probes (not run). Binding surfaces: the fresh TSV is not consumed by C, wasm, Go or Python replays.
=======
F2 — **B**, open, the statements marked SKIPPED in the table (D1.10, D1.12, D1.15, D1.16, D1.21, D1.22, D2.3, D2.18, D2.20, D3.6, D3.15 and others of D3, D5.1 to D5.6, D5.8 to D5.21, D6.2, D6.3, D6.5, D6.7, D6.9, D6.10, D7.6, D7.8 to D7.11). Closed by this recheck: D1.13, D2.1, D2.2, D2.4 to D2.17, D2.19, D2.21, D2.22, D3.1, D3.5, D3.9, D3.10, D4.1 to D4.7, D4.9 to D4.25, D7.1, D7.12. SKIPPED means unavailable evidence, never success. No tool was missing for the oracle (mpmath imports). Not checkable here: the sympy upstream listing (no network), coverage (llvm-tools missing), mutation probes (not run). Binding surfaces: C replays the fresh TSV (`replay::fresh_points_through_c_equal_oracle`, D5.7 closed); wasm, Go and Python replays do not read it (D5.11, D5.15, D5.19), and each unchecked D5 row names its surface and reason.
>>>>>>> origin/dev-001

F3 — closed. Cause of the first finding: the generated sample had zero successful rows for fibonacci, lucas, catalan, bell, factorial, double_factorial and subfactorial. Evidence now: for these seven families the fixture already holds every successful input 0..=max (`fixture_exhausts_successes` in tests/sverif.rs), so no successful input absent from the fixture exists. The other 31 functions have successful fresh rows (`replay_fresh` asserts at least one success or exhaustion). The oracle values of the fixture cover the successes; the fresh rows cover the Overflow side of these families.

Gate: `bash tools/gate.sh` exits 0 and its last line is `GATE GREEN` (Go step: golangci-lint reports `0 issues.`). Run it with the default temporary folder: the MATLAB package test refuses a TMPDIR inside the checkout (build_pkg: `Package output must be outside the checkout`), so a run-local TMPDIR stops the gate at that step. The earlier Wine runtime-storage limit is not retested.

SVERIF: B 2026-12-06 8be12264eb024da79a90be3e917d8f05b661c00c
