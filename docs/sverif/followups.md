KEY_TAIL: SVERIF-FIX-1-PROPERTY-TESTS
TITLE: Sequences SVERIF fix 1: property tests for D4 and the D2 gaps
SIZE: m
DEPENDS_ON: none
TEXT: Finding F2 (SKIPPED statements D1 and D3 incomplete checks, D4.1 to D4.25, D2.5, D2.10, D2.14, D2.22). Add tests in tests/sverif.rs that prove the property statements of docs/sverif/dod.md D4 on fresh points, and the D2 statements that had no test. No ignored test is turned on (the report has no finding of grade C, D or F). Files it may change: tests/sverif.rs. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given fresh n in the range, when F, L, binomial, Catalan, Bell, Stirling and factorial values are computed, then the identities of D4.1 to D4.6 hold exactly.
2. Given fresh arguments, when the polygonal, partition, prime and arithmetic functions run, then the identities of D4.7 to D4.13 hold exactly.
3. Given fresh sequences, when each transform, Berlekamp-Massey, the recurrence functions and guess run, then the round trips and consistency rules of D4.14 to D4.22 hold.
4. Given 1000 fresh u64 values near 2^32, 2^53, 2^63 and 2^64, when is_prime runs, then it equals the oracle (D2.10).

KEY_TAIL: SVERIF-FIX-2-BINDING-COVERAGE
TITLE: Sequences SVERIF fix 2: binding replay coverage for D5
SIZE: m
DEPENDS_ON: none
TEXT: Finding F2 (SKIPPED statements D5.1 to D5.21 on the surfaces present on the base: C, wasm, Go pure, Python ctypes). List, per surface, each function and each error variant that its replay test does not cover, and add the missing cases. Files it may change: capi/tests/replay.rs, capi/tests/smoke.c, tests/sverif.rs. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given capi/tests/replay.rs and smoke.c, when each of the 38 functions is searched, then each one is called at least once and each status code 1 to 6 is reached.
2. Given the Go and Python tests, when they are read, then each function and each error mapping is covered, or the gap is named.
3. Given the Overflow limits of D3.1, D3.5, D3.9 and D3.10, when they run through each surface, then they equal the Rust limits.

KEY_TAIL: SVERIF-FIX-3-DOD-AND-DOC-READS
TITLE: Sequences SVERIF fix 3: correct dod.md D3.2 and finish the D6 and D7 reads
SIZE: m
DEPENDS_ON: none
TEXT: Findings F1 and F2 (D1.22 needs writable Wine runtime storage for gate validation; D3.2, D4.8, D6.6 and D7.7 need corrected criteria in dod.md, SKIPPED D6.2 to D6.10 and D7.1 to D7.12). Correct the numbers of D3.2 in docs/sverif/dod.md (94 u64 and 187 u128 slices are Ok; 95 and 188 give Overflow) and add a test for each of D7.1 to D7.12 that can be a Rust test; read the docs for D6.2 to D6.10. Files it may change: docs/sverif/dod.md, docs/sverif/report.md, tests/sverif.rs. Limits: tests and docs only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given docs/sverif/dod.md, when D3.2 is read, then it names 95 u64 and 188 u128 as the first Overflow slice lengths.
2. Given tests/ and tools/oracle/, when D7.1 to D7.5 are checked, then each has a Rust test that passes.
3. Given the 38 public functions, when each doc is read, then units, range, errors, method and citation are present or the gap is named.

KEY_TAIL: SVERIF-FIX-4-FRESH-RANGES
TITLE: Sequences SVERIF fix 4: stratify fresh oracle sampling
SIZE: m
DEPENDS_ON: none
TEXT: Finding F3 and F2 fresh-point gaps. Update tools/sverif/fresh_points.py to select successful main-range inputs and boundary neighbours for every function, and regenerate tests/sverif/generated/fresh_points.tsv with the independent oracle. Extend tests/sverif.rs to enforce successful samples as well as freshness. No ignored tests to turn on. Only these three files may change; never change src/, tools/oracle/, tests/fixtures/ or tests/common/. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given each public function, when tests/sverif.rs validates the generated sample, then each family has successful main-range oracle rows and all rows are absent from the original fixture.
2. Given the seven all-Overflow families named in F3, when fresh replay runs, then it verifies successful exact results for both supported unsigned widths where applicable.
3. Given range endpoints and regime changes, when the generator selects inputs, then tests/sverif.rs proves that the required neighbouring cases are present and their oracle comparisons pass.
