# Milestone SEQ-MS-RELEASE-0b257e57: Release: the next version

- SEQ-GATE-PREFIX-CHECK-SKIPS-PLANNING | Gate prefix check skips docs/planning records | aa2023ab5ca65bf97d066ce91d29f50c47ef4d45
- SEQ-MUTANTS-1-ARITH | Sequences tests: kill the 32 mutants that the tests do not catch in src/arith.rs. | bad301b30bf5dfaf3a1820284b07532734608f66
  - SEQ-REFACTORY-1-CHECK-LINTS | Refactory 1: clear 1 lint standard v1 findings in `tools/lint/check_lints.py` with behaviour unchanged | 504dcbd8191fd2ef3ab61f217bf0081fc8007c5b
    - SEQ-LINT-STANDARD-V1 | Lint standard v1 for ricemath-sequences: strict lint tables, gate steps and a shrink-only baseline | a3ea763ce7b5b11b279c09ed6a998411252cafa5
- SEQ-MUTANTS-2-GUESS-TRANSFORM-COMBINATORIAL-FIBONACCI | Sequences tests: kill the 14 mutants that the tests do not catch in src/guess.rs, src/transform.rs, src/combinatorial.rs, src/fibonacci.rs, src/berlekamp_massey.rs and src/elementary.rs. | 8d51b13a942037586f48a8709438e4e31fe80ef1
- SEQ-PYTHON-PYO3-PYRMSEQUENCES | Python pyrmsequences by pyo3: a compiled module with the same names as the ctypes package, inside the same wheel | none (closed without a recorded merge)
  - SEQ-PYTHON-PYO3-PYRMSEQUENCES-1 | pyo3 (a): Cargo package python/pyo3 and the pyrmsequences error classes | 7211074c5375e2a7b25fa10c4e04537e2b965fd1
    - SEQ-PYTHON-WHEEL-PYRMSEQUENCES | Python wheel pyrmsequences: the Rust C library inside a platform wheel, import package pyrmsequences, gate step, wheel workflow | eb0cbf28b189954c46bc0680690b316d8bd3de25
  - SEQ-PYTHON-PYO3-PYRMSEQUENCES-2 | pyo3 (b): every public ctypes function in the pyo3 module, import switch and .pyi stubs | ea2f43b17faf519061de309a0aac60de7fdb5400
  - SEQ-PYTHON-PYO3-PYRMSEQUENCES-3 | pyo3 (c): replay through pyo3, maturin wheel, wheels workflow, gate wheel step and docs | 721da9ba68a6503c172bfae00c7ee7916e8ffabd
- SEQ-SVERIF-4-RECHECK-2 | Sequences SVERIF recheck 2: check the open findings again after the fix rows, write the new grade and the next follow-ups | cf7f4b89b2f7a4702cd905cfcf74a7ef0d5b1c01
  - SEQ-SVERIF-FIX-R2-2-FRESH-SAMPLE-SIZES | Sequences SVERIF fix R2 2: reach the sample sizes of D2.3, D2.18 and D2.20 | fd5cb5627a05047ab7b39ffe6461e2bd183385c4
  - SEQ-SVERIF-FIX-R2-3-D3-ARGUMENT-AUDIT | Sequences SVERIF fix R2 3: test the remaining D3 argument edges | 640d9223ed33c36e80ec0a960af2edcb3bc18114
  - SEQ-SVERIF-FIX-R2-5-DOC-AND-FIXTURE-READS | Sequences SVERIF fix R2 5: record the D6 and D7 reads | 4fffa53a3468cf71aa080914aaf42548d93f7cc1
