KEY_TAIL: SVERIF-FIX-R3-1-C-HEADER-AUDIT
TITLE: Sequences SVERIF fix R3 1: audit the C header, statuses and null pointers
SIZE: m
DEPENDS_ON: none
TEXT: Finding F2 (D5.1 to D5.6, D5.20 C part, D5.21 C part; no ignored test). Diff the functions of the C header against the 38 Rust names, reach status codes 5 and 6 or record why they cannot occur, call each pointer argument with null, and read the C argument order against the spec signatures. Record each result in docs/sverif/report.md. Files it may change: capi/tests/replay.rs, docs/sverif/report.md. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the C header, when its function names are compared with the 38 Rust names, then the two lists are equal (D5.1).
2. Given each pointer argument of each C function, when it is null, then the call returns the documented status and does not crash (D5.3).
3. Given docs/sverif/report.md, when D5.1 to D5.6 are read, then each is yes or no with the test or command, or SKIPPED with the reason.

KEY_TAIL: SVERIF-FIX-R3-2-WASM-FRESH-REPLAY
TITLE: Sequences SVERIF fix R3 2: replay the fresh TSV through wasm
SIZE: m
DEPENDS_ON: none
TEXT: Finding F2 (D5.8 to D5.11, D5.20 and D5.21 wasm part; no ignored test). Add a node script that reads tests/sverif/generated/fresh_points.tsv, compares the 38 exported names and the `.d.ts` names with the Rust names, maps each status value to its name, and passes u64, u128 and i128 arguments above 2^53. Files it may change: wasm/tests/, docs/sverif/report.md. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the fresh TSV, when the wasm replay runs, then each row equals the O column or its error kind (D5.11).
2. Given the wasm exports and the `.d.ts` file, when their names are compared with the 38 Rust names, then they are equal (D5.8, D5.10).
3. Given an argument above 2^53, when it passes through wasm, then the result equals the Rust result (D5.10).

KEY_TAIL: SVERIF-FIX-R3-3-GO-FRESH-REPLAY
TITLE: Sequences SVERIF fix R3 3: replay the fresh TSV through Go
SIZE: m
DEPENDS_ON: none
TEXT: Finding F2 (D5.12 to D5.15, D5.20 and D5.21 Go part; no ignored test). Add a Go test that reads tests/sverif/generated/fresh_points.tsv, counts the exported functions against the 38 names, checks that each typed error satisfies `errors.Is` for exactly one sentinel, and compares the Go Overflow limits with the Rust limits. Files it may change: go/*_test.go, docs/sverif/report.md. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the fresh TSV, when the Go replay runs, then each row equals the O column or its error kind (D5.15).
2. Given each typed Go error, when `errors.Is` is called with each sentinel, then exactly one sentinel matches (D5.13).
3. Given the Go package, when its exported functions are counted, then there are the 38 names of the Rust crate (D5.12).

KEY_TAIL: SVERIF-FIX-R3-4-PYTHON-FRESH-REPLAY
TITLE: Sequences SVERIF fix R3 4: replay the fresh TSV through Python
SIZE: m
DEPENDS_ON: none
TEXT: Finding F2 (D5.16 to D5.19, D5.20 and D5.21 Python part; no ignored test). Add a Rust or node check, or a binding test in the language of the binding, that reads tests/sverif/generated/fresh_points.tsv through the Python module, compares `__all__` and the `.pyi` stub with the 38 names, maps codes 4, 5 and 6 to the base error, and passes ints above u64 and out of range. Files it may change: python/tests/, docs/sverif/report.md. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the fresh TSV, when the Python replay runs, then each row equals the O column or its error kind (D5.19).
2. Given `__all__` and the `.pyi` stub, when they are compared with the 38 Rust names, then they are equal (D5.16).
3. Given an int above u64 or below zero, when it is passed, then the documented error class is raised (D5.17, D5.18).

KEY_TAIL: SVERIF-FIX-R3-5-DOC-STATEMENTS
TITLE: Sequences SVERIF fix R3 5: complete the function docs of D3.21, D3.33, D6.2, D6.3, D6.5
SIZE: m
DEPENDS_ON: none
TEXT: Findings F2 (D3.21, D3.33, D6.2, D6.3) and F4 (D6.5); no ignored test. State the order of the checked steps in the Euler transform docs, the buffer state after an error for every slice function, the D45 sentence "not applicable; exact integer" in each module, and read the range, error order and citation of each of the 38 function docs against its spec. Change no function body. Files it may change: src/*.rs (doc comments only), docs/sverif/report.md. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given src/euler_transform.rs, when its docs are read, then they name the order of the checked steps (D3.21).
2. Given each function with a slice output, when its docs are read, then they state the buffer state after an error (D3.33).
3. Given each module of src/, when `rg -c "not applicable; exact integer" src/*.rs` runs, then each module with a public function has a match (D6.5).
4. Given docs/sverif/report.md, when D3.21, D3.33, D6.2, D6.3 and D6.5 are read, then each is yes with the lines read.

KEY_TAIL: SVERIF-FIX-R3-6-ARITH-ORACLE-AND-MUTANTS
TITLE: Sequences SVERIF fix R3 6: oracle unit tests of arith and mutation probes
SIZE: m
DEPENDS_ON: none
TEXT: Findings F4 (D7.11) and F2 (D7.9); no ignored test. Replace the typed constants of the unit tests in src/arith.rs with values from the oracle fixture or from a test-local independent computation, and run five mutation probes (cargo-mutants on chosen functions) and record that the tests kill each one. Files it may change: src/arith.rs (test module only), tests/sverif.rs, docs/sverif/report.md. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the unit tests of src/arith.rs, when they are read, then each expected value comes from the oracle or a test-local independent computation (D7.11).
2. Given five mutants of the crate, when `cargo test --offline` runs on each, then a test fails for each mutant (D7.9).
3. Given docs/sverif/report.md, when D7.9 and D7.11 are read, then each is yes with the test or command.
