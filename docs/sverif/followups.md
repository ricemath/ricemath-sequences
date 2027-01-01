KEY_TAIL: SVERIF-FIX-R4-1-PYTHON-SIGNATURES-LIMITS
TITLE: Sequences SVERIF fix R4 1: Python runtime signatures and limits
SIZE: m
DEPENDS_ON: none
TEXT: Finding F2 (D5.20 and D5.21, Python part; no ignored test). Read `inspect.signature` or the docstring of each of the 38 Python functions against the Rust argument names, and sweep the first Overflow index of the one-argument families (D3.1, D3.5, D3.9, D3.10) through Python against the Rust limits. Files it may change: python/tests/test_sverif_fresh.py, docs/sverif/report.md. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the 38 functions of the Python module, when their runtime parameter names are read, then they equal the Rust names in the Rust order for the Python-visible arguments (D5.21).
2. Given fibonacci, lucas, catalan, bell, factorial, double_factorial and subfactorial, when Python finds the last n without Overflow, then it equals the Rust limit and n + 1 raises the overflow error (D5.20).
3. Given docs/sverif/report.md, when D5.20 and D5.21 are read, then each is yes with the test name, or SKIPPED with the reason.

KEY_TAIL: SVERIF-FIX-R4-2-WASM-BINOMIAL-LIMITS
TITLE: Sequences SVERIF fix R4 2: sweep binomial and stirling limits in wasm
SIZE: m
DEPENDS_ON: none
TEXT: Finding F2 (D5.20, wasm part of D3.5; no ignored test). Extend `checkBoundaries` of wasm/tests/fresh-replay.mjs with a BigInt sweep of the binomial and Stirling Overflow boundary. Files it may change: wasm/tests/fresh-replay.mjs, docs/sverif/report.md. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given binomial and stirling in wasm, when the largest argument without Overflow is searched with BigInt, then the result equals the Rust limit.
2. Given one argument past that limit, when it is called in wasm, then the call reports Overflow.

KEY_TAIL: SVERIF-FIX-R4-3-C-WIDE-STRUCTS
TITLE: Sequences SVERIF fix R4 3: decide the 128-bit C types of D5.5
SIZE: m
DEPENDS_ON: none
TEXT: Finding F2 (D5.5 is no; no ignored test). The header uses native `__int128` typedefs, not structs. Either correct the criterion text of D5.5 in docs/sverif/dod.md or record the type form as the accepted design with the test that round-trips the values. Files it may change: docs/sverif/dod.md, docs/sverif/report.md. Limits: documents only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given docs/sverif/dod.md, when D5.5 is read, then it states the type form of the 128-bit C values that the header has.
2. Given `capi/tests/replay.rs::wide_integers_round_trip`, when it runs, then it passes and D5.5 is yes in the report.

STATUS (fix row SEQ-SVERIF-FIX-OPEN-FINDINGS):
- SVERIF-FIX-R4-1-PYTHON-SIGNATURES-LIMITS: repaired. Proof: `python3 -m pytest python/tests/test_sverif_fresh.py` (test_runtime_parameter_names_equal_rust_names_in_rust_order, test_python_overflow_limit_equals_exact_limit); D5.20 and D5.21 are yes in report.md.
- SVERIF-FIX-R4-2-WASM-BINOMIAL-LIMITS: repaired. Proof: `node wasm/tests/fresh-replay.mjs <wasm>` runs the BigInt sweep of binomial, stirling2 and stirling1 in `checkBoundaries`.
- SVERIF-FIX-R4-3-C-WIDE-STRUCTS: repaired. Proof: the native `__int128` typedef form is the accepted design, stated in dod.md D5.5; `capi/tests/replay.rs::wide_integers_round_trip` passes and D5.5 is yes in report.md.
