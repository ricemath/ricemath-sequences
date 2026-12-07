KEY_TAIL: SVERIF-FIX-R2-1-DOD-CRITERIA
TITLE: Sequences SVERIF fix R2 1: correct dod.md D4.8, D6.6 and D7.7
SIZE: m
DEPENDS_ON: none
TEXT: Finding F1 (D4.8, D6.6, D7.7; no ignored test). Correct the three criteria in docs/sverif/dod.md: D4.8 says fibonacci_index(fibonacci(n)) = Some(n) for n >= 2 but the smallest-index rule gives Some(1) for F(1)=F(2)=1; D6.6 must allow a descriptive locator such as "route X values only" with read:none; D7.7 must exempt the infallible is_prime and primes_into from the error row. Then mark the three rows yes in docs/sverif/report.md. Files it may change: docs/sverif/dod.md, docs/sverif/report.md. Limits: docs only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given docs/sverif/dod.md, when D4.8 is read, then it states the smallest-index rule and index(1) = Some(1).
2. Given docs/sverif/dod.md, when D6.6 and D7.7 are read, then each names the descriptive-locator exception and the infallible-function exception.
3. Given docs/sverif/report.md, when F1 is read, then it is marked closed and D4.8, D6.6, D7.7 are yes.

KEY_TAIL: SVERIF-FIX-R2-2-FRESH-SAMPLE-SIZES
TITLE: Sequences SVERIF fix R2 2: reach the sample sizes of D2.3, D2.18 and D2.20
SIZE: m
DEPENDS_ON: none
TEXT: Finding F2 (D2.3, D2.18, D2.20, D3.15, D1.16; no ignored test). Extend tools/sverif/fresh_points.py to draw 20 binomial pairs, berlekamp_massey rows with primes p below 2^64, linear_recurrence_nth_mod rows with n near 2^64-1 and non-prime p, and one 100000-term prime prefix; regenerate tests/sverif/generated/fresh_points.tsv; assert the counts in tests/sverif.rs. Use `python3 -I`, or `~/.venvs/sverif/bin/python -I` when mpmath is missing. Files it may change: tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, tests/sverif.rs. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the generated TSV, when binomial rows are counted, then there are at least 20 pairs absent from the fixture.
2. Given the generated TSV, when berlekamp_massey and linear_recurrence_nth_mod rows are read, then they include a prime p above 2^63, a non-prime p and an n above 2^63.
3. Given the head, when `cargo test --offline --test sverif` runs, then every test passes in under 5 seconds each.

KEY_TAIL: SVERIF-FIX-R2-3-D3-ARGUMENT-AUDIT
TITLE: Sequences SVERIF fix R2 3: test the remaining D3 argument edges
SIZE: m
DEPENDS_ON: none
TEXT: Finding F2 (D3.6, D3.17, D3.18, D3.20 to D3.25, D3.29, D3.30, D3.32, D3.33; no ignored test). Add tests in tests/sverif.rs for each of these statements: all four empty transform cases, all Euler out and work length permutations, the BM boundary lengths, guess buffer sizes, and the error order for each multi-invalid argument pair. Files it may change: tests/sverif.rs. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given each empty input of the four transform families, when called, then the result matches dod.md D3.20.
2. Given each short out or work buffer of Euler, inverse Euler and BM, when called, then the error kind and index match D3.22 and D3.23.
3. Given each pair of invalid arguments, when called, then InvalidInput comes before Overflow as D3.32 states.

KEY_TAIL: SVERIF-FIX-R2-4-BINDING-FRESH-REPLAY
TITLE: Sequences SVERIF fix R2 4: replay the fresh TSV through the bindings
SIZE: m
DEPENDS_ON: none
TEXT: Finding F2 (D5.1 to D5.21: the fresh TSV is not replayed by C, wasm, Go or Python; codes 5 and 6 are named gaps). Add a fresh-point replay to capi/tests/replay.rs that reads tests/sverif/generated/fresh_points.tsv, and list per surface the statements of D5 that stay unchecked. Files it may change: capi/tests/replay.rs, tests/sverif.rs, docs/sverif/report.md. Limits: tests and docs only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the fresh TSV, when capi/tests/replay.rs runs, then each row through the C functions equals the O column or its error kind.
2. Given the report, when D5.7 is read, then it is yes with the test name.
3. Given the Go, wasm and Python surfaces, when the report is read, then each unchecked D5 statement names its reason.

KEY_TAIL: SVERIF-FIX-R2-5-DOC-AND-FIXTURE-READS
TITLE: Sequences SVERIF fix R2 5: record the D6 and D7 reads
SIZE: m
DEPENDS_ON: none
TEXT: Finding F2 (D6.2, D6.3, D6.5, D6.7, D6.9, D6.10, D7.6, D7.8, D7.10, D7.11). Read the docs and fixtures that these statements name, add a Rust test where one can check it (fixture columns for D7.6, an Overflow row where the exact value fits for D7.8, test names for D7.10), and record each result in the report. Files it may change: tests/sverif.rs, docs/sverif/report.md. Limits: tests and docs only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given tests/fixtures/values.tsv, when every row is scanned, then each row has o and x or a stated reason (D7.6).
2. Given the fixture, when the transform and guess rows are scanned, then a row exists where the C5 rule gives Overflow though the exact value fits (D7.8).
3. Given the report, when D6.2 to D6.10 and D7.10, D7.11 are read, then each is yes or no with the line read, or SKIPPED with the reason.
