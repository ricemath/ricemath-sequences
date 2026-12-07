# SVERIF verification report

Assessment date: 2026-12-06. Base: `9495a100224a643b517380ccc7c33bbe26aaec54`. Grade **B**: existing exact replay tests pass; additional validation and documentation work remains. No C, D or F numerical finding was demonstrated. No protected implementation was changed. This is a finite check, not a proof for every integer in the domain.

Evidence abbreviations: `sverif::` names a test in `tests/sverif.rs`. The retained generator produced 228 rows: six for each of 38 functions. The header records mpmath 1.3.0 and upstream sympy 1.14.0. Values were retained, never transcribed or regenerated here. `fresh_rows_are_not_fixture_rows` passes; exact integer arguments have no float-rounding issue. The first 13 focused tests pass (0 ignored), in 0.38 seconds total. A fourteenth test now checks this report against all statement ids and validates its grade footer; the latest run passed all 14 tests in 0.58 seconds. `cargo test --offline --locked -j 2 --test sverif -- --ignored` reports `running 0 tests` and `0 passed; 0 failed; 14 filtered out`; no ignored C/D/F witness is required.

| Statement | Result | Evidence / limit |
|---|---|---|
| D1.1 | yes | `python3 -I tools/check_specs.py`: 11 specs, 38 functions, 38 implemented, all consistent. |
| D1.2 | yes | `python3 -I tools/check_specs.py`: 11 specs, 38 functions, 38 implemented, all consistent. |
| D1.3 | yes | `python3 -I tools/check_specs.py`: 11 specs, 38 functions, 38 implemented, all consistent. |
| D1.4 | yes | `python3 -I tools/check_specs.py`: 11 specs, 38 functions, 38 implemented, all consistent. |
| D1.5 | yes | `python3 -I tools/check_specs.py`: 11 specs, 38 functions, 38 implemented, all consistent. |
| D1.6 | yes | `python3 -I tools/check_specs.py`: 11 specs, 38 functions, 38 implemented, all consistent. |
| D1.7 | yes | `python3 -I tools/check_specs.py`: 11 specs, 38 functions, 38 implemented, all consistent. |
| D1.8 | yes | `python3 -I tools/check_specs.py`: 11 specs, 38 functions, 38 implemented, all consistent. |
| D1.9 | yes | `python3 -I tools/check_specs.py`: 11 specs, 38 functions, 38 implemented, all consistent. |
| D1.10 | SKIPPED | F2: check_specs validates inventory; exact signature diff not completed. |
| D1.11 | yes | Read `src/lib.rs:75`: Error, Uint and the 38 root function exports. |
| D1.12 | SKIPPED | F2: Uint is privately sealed with only u64/u128 implementations; downstream compile-fail probe not run. |
| D1.13 | SKIPPED | F2: Fresh generic adapters exercise both widths, but seven families have only fresh Overflow rows (F3). |
| D1.14 | yes | Spec signatures and `tests/sverif.rs` adapters use Uint, u64 and i128 as specified. |
| D1.15 | SKIPPED | F2: No excluded-family API seen in root exports; complete exclusion search not performed. |
| D1.16 | SKIPPED | F2: sympy is absent; upstream public listing unavailable. |
| D1.17 | yes | `rg -n "todo!\|unimplemented!\|panic!" src/`: no matches (exit 1). |
| D1.18 | yes | `python3 -I tools/check_specs.py`: 11 specs, 38 functions, 38 implemented, all consistent. |
| D1.19 | yes | Read `src/error.rs`: the three variants, non_exhaustive, Display and core::error::Error. |
| D1.20 | yes | Read Cargo.toml and src/lib.rs: no dependencies, std default, no_std conditional, publish false, forbid unsafe. |
| D1.21 | SKIPPED | F2: Gate includes thumb build; separate allocation audit not completed. |
| D1.22 | SKIPPED | F2: gate reached the final XLL Wine harness, which cannot create its server directory on the read-only runtime filesystem; no GATE GREEN result. |
| D2.1 | SKIPPED | F2: F3: all six fresh Fibonacci and Lucas rows are Overflow, not ten successful fresh n. |
| D2.2 | SKIPPED | F2: Required independent check not completed; existing replay/property coverage is not a proof of the full statement. |
| D2.3 | SKIPPED | F2: Six fresh binomial pairs pass, fewer than the twenty specified. |
| D2.4 | SKIPPED | F2: Required independent check not completed; existing replay/property coverage is not a proof of the full statement. |
| D2.5 | SKIPPED | F2: Required independent check not completed; existing replay/property coverage is not a proof of the full statement. |
| D2.6 | SKIPPED | F2: Required independent check not completed; existing replay/property coverage is not a proof of the full statement. |
| D2.7 | SKIPPED | F2: Required independent check not completed; existing replay/property coverage is not a proof of the full statement. |
| D2.8 | SKIPPED | F2: Required independent check not completed; existing replay/property coverage is not a proof of the full statement. |
| D2.9 | SKIPPED | F2: Required independent check not completed; existing replay/property coverage is not a proof of the full statement. |
| D2.10 | SKIPPED | F2: Six fresh primality inputs pass, fewer than the 1000 specified; sympy unavailable for another draw. |
| D2.11 | SKIPPED | F2: Required independent check not completed; existing replay/property coverage is not a proof of the full statement. |
| D2.12 | SKIPPED | F2: Required independent check not completed; existing replay/property coverage is not a proof of the full statement. |
| D2.13 | SKIPPED | F2: Required independent check not completed; existing replay/property coverage is not a proof of the full statement. |
| D2.14 | SKIPPED | F2: Required independent check not completed; existing replay/property coverage is not a proof of the full statement. |
| D2.15 | SKIPPED | F2: Required independent check not completed; existing replay/property coverage is not a proof of the full statement. |
| D2.16 | SKIPPED | F2: Required independent check not completed; existing replay/property coverage is not a proof of the full statement. |
| D2.17 | SKIPPED | F2: Required independent check not completed; existing replay/property coverage is not a proof of the full statement. |
| D2.18 | SKIPPED | F2: Required independent check not completed; existing replay/property coverage is not a proof of the full statement. |
| D2.19 | SKIPPED | F2: Required independent check not completed; existing replay/property coverage is not a proof of the full statement. |
| D2.20 | SKIPPED | F2: Required independent check not completed; existing replay/property coverage is not a proof of the full statement. |
| D2.21 | SKIPPED | F2: Required independent check not completed; existing replay/property coverage is not a proof of the full statement. |
| D2.22 | SKIPPED | F2: Required independent check not completed; existing replay/property coverage is not a proof of the full statement. |
| D2.23 | yes | All fresh replay adapters compare exact output text with O and, where present, X; 13 SVERIF tests pass. |
| D3.1 | SKIPPED | F2: Fibonacci endpoints tested; Lucas endpoints not separately audited. |
| D3.2 | yes | dod.md now names 94 u64 and 187 u128 as Ok and 95 u64 and 188 u128 as the first Overflow lengths; `fibonacci_limits_and_into` proves it. |
| D3.3 | yes | `sverif::fibonacci_limits_and_into`: 0, 1 and u128::MAX handled. |
| D3.4 | yes | `sverif::combinatorial_and_polygonal_argument_errors` passes. |
| D3.5 | SKIPPED | F2: Required independent check not completed; existing replay/property coverage is not a proof of the full statement. |
| D3.6 | SKIPPED | F2: Required independent check not completed; existing replay/property coverage is not a proof of the full statement. |
| D3.7 | yes | `sverif::combinatorial_and_polygonal_argument_errors` passes. |
| D3.8 | yes | `sverif::combinatorial_and_polygonal_argument_errors` passes. |
| D3.9 | SKIPPED | F2: Required independent check not completed; existing replay/property coverage is not a proof of the full statement. |
| D3.10 | SKIPPED | F2: Required independent check not completed; existing replay/property coverage is not a proof of the full statement. |
| D3.11 | yes | `sverif::primes_and_arithmetic_edges` passes. |
| D3.12 | yes | `sverif::primes_and_arithmetic_edges` passes. |
| D3.13 | yes | `sverif::primes_and_arithmetic_edges` passes. |
| D3.14 | yes | `sverif::primes_and_arithmetic_edges` passes. |
| D3.15 | SKIPPED | F2: Fresh prime prefixes pass, but no fresh 100000-term oracle prefix. |
| D3.16 | yes | `sverif::primes_and_arithmetic_edges` passes. |
| D3.17 | SKIPPED | F2: Required independent check not completed; existing replay/property coverage is not a proof of the full statement. |
| D3.18 | SKIPPED | F2: Required independent check not completed; existing replay/property coverage is not a proof of the full statement. |
| D3.19 | yes | `sverif::transform_argument_errors`: lengths 128 and 129 checked. |
| D3.20 | SKIPPED | F2: Short outputs and one empty transform tested; all four empty cases not separately audited. |
| D3.21 | SKIPPED | F2: Required independent check not completed; existing replay/property coverage is not a proof of the full statement. |
| D3.22 | SKIPPED | F2: Short Euler out and inverse work tested; remaining permutations not separately audited. |
| D3.23 | SKIPPED | F2: Invalid BM p, seq, out and work tested; work length 2len+2 matches test setup; full boundary audit deferred. |
| D3.24 | SKIPPED | F2: Required independent check not completed; existing replay/property coverage is not a proof of the full statement. |
| D3.25 | SKIPPED | F2: Required independent check not completed; existing replay/property coverage is not a proof of the full statement. |
| D3.26 | yes | `sverif::recurrence_argument_errors` passes. |
| D3.27 | yes | `sverif::recurrence_argument_errors` passes. |
| D3.28 | yes | `sverif::doubling_recurrence_overflow_boundary`: n=126 succeeds; n=128 overflows; n=127 is not separately asserted. |
| D3.29 | SKIPPED | F2: Short guess buffers and None example pass; full underdetermined-family proof deferred. |
| D3.30 | SKIPPED | F2: Required independent check not completed; existing replay/property coverage is not a proof of the full statement. |
| D3.31 | yes | `sverif::error_variants_reachable` checks all three variants. |
| D3.32 | SKIPPED | F2: Representative precedence passes; every multi-invalid argument order not audited. |
| D3.33 | SKIPPED | F2: Required independent check not completed; existing replay/property coverage is not a proof of the full statement. |
| D4.1 | SKIPPED | F2: Required independent check not completed; existing replay/property coverage is not a proof of the full statement. |
| D4.2 | SKIPPED | F2: Required independent check not completed; existing replay/property coverage is not a proof of the full statement. |
| D4.3 | SKIPPED | F2: Required independent check not completed; existing replay/property coverage is not a proof of the full statement. |
| D4.4 | SKIPPED | F2: Required independent check not completed; existing replay/property coverage is not a proof of the full statement. |
| D4.5 | SKIPPED | F2: Required independent check not completed; existing replay/property coverage is not a proof of the full statement. |
| D4.6 | SKIPPED | F2: Required independent check not completed; existing replay/property coverage is not a proof of the full statement. |
| D4.7 | SKIPPED | F2: Required independent check not completed; existing replay/property coverage is not a proof of the full statement. |
| D4.8 | no | F1: `tests/fibonacci.rs::types_and_forms_agree` explicitly maps n=2 to index 1, the smallest index of F(2)=1. |
| D4.9 | SKIPPED | F2: Required independent check not completed; existing replay/property coverage is not a proof of the full statement. |
| D4.10 | SKIPPED | F2: Required independent check not completed; existing replay/property coverage is not a proof of the full statement. |
| D4.11 | SKIPPED | F2: Required independent check not completed; existing replay/property coverage is not a proof of the full statement. |
| D4.12 | SKIPPED | F2: Required independent check not completed; existing replay/property coverage is not a proof of the full statement. |
| D4.13 | SKIPPED | F2: Required independent check not completed; existing replay/property coverage is not a proof of the full statement. |
| D4.14 | SKIPPED | F2: Required independent check not completed; existing replay/property coverage is not a proof of the full statement. |
| D4.15 | SKIPPED | F2: Required independent check not completed; existing replay/property coverage is not a proof of the full statement. |
| D4.16 | SKIPPED | F2: Required independent check not completed; existing replay/property coverage is not a proof of the full statement. |
| D4.17 | SKIPPED | F2: Required independent check not completed; existing replay/property coverage is not a proof of the full statement. |
| D4.18 | SKIPPED | F2: Required independent check not completed; existing replay/property coverage is not a proof of the full statement. |
| D4.19 | SKIPPED | F2: Required independent check not completed; existing replay/property coverage is not a proof of the full statement. |
| D4.20 | SKIPPED | F2: Required independent check not completed; existing replay/property coverage is not a proof of the full statement. |
| D4.21 | SKIPPED | F2: Required independent check not completed; existing replay/property coverage is not a proof of the full statement. |
| D4.22 | SKIPPED | F2: Required independent check not completed; existing replay/property coverage is not a proof of the full statement. |
| D4.23 | SKIPPED | F2: Required independent check not completed; existing replay/property coverage is not a proof of the full statement. |
| D4.24 | SKIPPED | F2: Required independent check not completed; existing replay/property coverage is not a proof of the full statement. |
| D4.25 | SKIPPED | F2: Required independent check not completed; existing replay/property coverage is not a proof of the full statement. |
| D5.1 | SKIPPED | F2: C smoke calls all families; header-to-scope exact inventory not independently checked. |
| D5.2 | SKIPPED | F2: C smoke metadata checks kind names 0 through 7; full variant mapping audit deferred. |
| D5.3 | SKIPPED | F2: C smoke has null-pointer calls; exhaustive null positions and panic containment audit deferred. |
| D5.4 | SKIPPED | F2: Required independent check not completed; existing replay/property coverage is not a proof of the full statement. |
| D5.5 | SKIPPED | F2: Required independent check not completed; existing replay/property coverage is not a proof of the full statement. |
| D5.6 | SKIPPED | F2: C replay compares every fixture call to core; full independent oracle chain audit deferred. |
| D5.7 | SKIPPED | F2: Fresh TSV is replayed only by Rust, not through C. |
| D5.8 | SKIPPED | F2: wasm replay enforces seen.size == functionNames.length; independent 38-name comparison deferred. |
| D5.9 | SKIPPED | F2: Required independent check not completed; existing replay/property coverage is not a proof of the full statement. |
| D5.10 | SKIPPED | F2: Required independent check not completed; existing replay/property coverage is not a proof of the full statement. |
| D5.11 | SKIPPED | F2: wasm replay checks native fixture bits, not fresh TSV. |
| D5.12 | SKIPPED | F2: Required independent check not completed; existing replay/property coverage is not a proof of the full statement. |
| D5.13 | SKIPPED | F2: Go replay maps InvalidInput, Overflow and NoValue; errors.Is coverage audit deferred. |
| D5.14 | SKIPPED | F2: Required independent check not completed; existing replay/property coverage is not a proof of the full statement. |
| D5.15 | SKIPPED | F2: Go replays values.tsv with O/X and type overflow; fresh TSV is not replayed. |
| D5.16 | SKIPPED | F2: replay FUNCTIONS has 38 names; __all__/stub equality not independently audited. |
| D5.17 | SKIPPED | F2: Python tests exercise InvalidInputError, SequencesOverflowError and NoValueError; other codes not audited. |
| D5.18 | SKIPPED | F2: Required independent check not completed; existing replay/property coverage is not a proof of the full statement. |
| D5.19 | SKIPPED | F2: Python replays native fixture records, not fresh TSV. |
| D5.20 | SKIPPED | F2: No four-surface fresh boundary sweep exists. |
| D5.21 | SKIPPED | F2: Required independent check not completed; existing replay/property coverage is not a proof of the full statement. |
| D5.22 | yes | Only the four surfaces named in dod.md are assessed; absent/open chains are excluded as requested. |
| D6.1 | yes | `python3 -I tools/lint/check_fn_docs.py`: required function sections present; gate cargo doc checks public docs. |
| D6.2 | SKIPPED | F2: Section checker passes; function-by-function semantic range/error-order audit incomplete. |
| D6.3 | SKIPPED | F2: Module/spec citations present; per-function citation alignment not fully read. |
| D6.4 | yes | Gate ran 40 doctests; output names examples for all 38 functions plus two crate examples. |
| D6.5 | SKIPPED | F2: Integer-only scope makes f32/f64 inapplicable; per-function Uint wording audit incomplete. |
| D6.6 | no | F1: spec/linear_recurrence.yaml also has locator "route X values only" with read:none; this is a descriptive route, not an invented page. |
| D6.7 | SKIPPED | F2: Required independent check not completed; existing replay/property coverage is not a proof of the full statement. |
| D6.8 | yes | Read PROVENANCE.md: sympy, stdlib, OEIS reference policy, Massey, Fiduccia and math-prime-util are listed. |
| D6.9 | SKIPPED | F2: Required independent check not completed; existing replay/property coverage is not a proof of the full statement. |
| D6.10 | SKIPPED | F2: Required independent check not completed; existing replay/property coverage is not a proof of the full statement. |
| D7.1 | yes | Read oracle imports and evaluate routes: exact Python/sympy; no crate call. C/core parity alone is not used as independent oracle evidence. |
| D7.2 | yes | `python3 -I tools/check_fixtures.py`: 3 files match MANIFEST (fixture plus two generator sources). |
| D7.3 | yes | values.tsv header: generator version 1, date 2026-12-01, Python 3.14.4, sympy 1.14.0. |
| D7.4 | yes | `no_tolerance_no_allow_and_ignore_has_reason` in tests/sverif.rs scans tests/ for tolerance words. |
| D7.5 | yes | `python3 -I tools/lint/check_lints.py`: ok, 0 baseline exceptions. SVERIF has no ignored tests or lint exceptions. | `no_tolerance_no_allow_and_ignore_has_reason` re-proves it in Rust. |
| D7.6 | SKIPPED | F2: Required independent check not completed; existing replay/property coverage is not a proof of the full statement. |
| D7.7 | no | F1: infallible is_prime and primes_into have no error result; requiring an error row for every function is inapplicable. |
| D7.8 | SKIPPED | F2: Required independent check not completed; existing replay/property coverage is not a proof of the full statement. |
| D7.9 | SKIPPED | F2: cargo-mutants installed; five fresh mutation probes not run. |
| D7.10 | SKIPPED | F2: Required independent check not completed; existing replay/property coverage is not a proof of the full statement. |
| D7.11 | SKIPPED | F2: Required independent check not completed; existing replay/property coverage is not a proof of the full statement. |
| D7.12 | yes | `doc_examples_each_test_asserts` in tests/sverif.rs: every test of tests/doc_examples.rs asserts or replays. |

## Findings and tools

F1 — **B**, criterion/document discrepancies: D3.2, D4.8, D6.6, D7.7. D3.2 requires Overflow for 94 u64 and 187 u128 prefix entries; actual is Ok(()), because the final indices are 93 and 186. The next lengths overflow. D4.8 overlooks F(1)=F(2)=1 and the documented smallest-index rule; index(1)=Some(1). D6.6's literal locator restriction does not account for descriptive route-X locators. D7.7 cannot require error rows for infallible calls. These are not numerical defects; no deliberately false ignored assertion is added. Follow-up 3 corrects the criteria.

F2 — **B**, all SKIPPED statements in the table, grouped here as required. SKIPPED denotes unavailable evidence, never success. Existing passing suites do not establish all compound statements, requested fresh sample sizes, mutation probes or semantic doc reads. Follow-ups 1–3 finish these checks. The public-api subcommand is absent; root pub-use lines and check_specs were used instead. sympy is absent from system Python; no local copy was found under target/. No network was used under this run's network restriction. Fresh regeneration and the upstream listing are SKIPPED. `cargo llvm-cov --offline --locked -j 2 --summary-only` is installed but failed because llvm-tools-preview is missing and its installation cannot write the toolchain cache (read-only filesystem); coverage is SKIPPED, never correctness evidence. cargo-mutants is installed; mutation experiments were not run. No unavailable tool was silently reported as passing.

Binding reads: C replay compares ABI results/errors with core and smoke.c calls every family; metadata names all status kinds. Go replay compares exact O/X fixture values and maps all three core errors. Python's FUNCTIONS table names 38 adapters, and its tests explicitly exercise InvalidInput, Overflow and NoValue. wasm replay demands every numbered function and exact native bits/status/detail. No missing function was demonstrated in the four present surfaces. The fresh TSV is not consumed by these binding replays. Exhaustive function-by-error coverage, C panic/unknown reachability and wasm/Python non-core status coverage remain SKIPPED (F2), so this report makes no claim that every error path is tested. Open/absent chains are excluded.

F3 — **B**, fresh main-range coverage gap (D1.13, D2.1, D2.4, D2.6). Counting successful rows in the generated TSV shows zero for fibonacci, lucas, catalan, bell, factorial, double_factorial and subfactorial: all six inputs per family are Overflow cases. Existing module fixture tests cover their main ranges; the fresh sample does not add that evidence. Follow-up 4 must stratify the generator and regenerate values from the independent oracle.

Gate: the prescribed checkout-local TMPDIR run exited 1 at MATLAB package installation: "Package output must be outside the checkout". A retry uses isolated system temporary storage, with XDG_CACHE_HOME still checkout-local; that retry passed Octave and Excel but Wine could not write its inherited runtime directory. Isolating XDG_RUNTIME_DIR and temporary storage did not redirect Wine server storage; the focused XLL harness still exits 1 with "wineserver: mkdir ...: Read-only file system". The full gate therefore remains SKIPPED (F2), not green. All preceding stages passed, including 14 SVERIF tests, 40 doctests, Go/Perl, 766 C checks, 125 Python tests, 2698-row wasm and MATLAB replays, and 22 Excel tests. Rerun `bash tools/gate.sh` where Wine has writable runtime storage; no protected source or gate change was made. No source or binding changes are authorized by these findings.

SVERIF: B 2026-12-06 9495a100224a643b517380ccc7c33bbe26aaec54
