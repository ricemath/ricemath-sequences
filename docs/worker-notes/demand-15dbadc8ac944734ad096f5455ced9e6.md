This attempt addresses the two author post-check findings in the Python example test.
Read the repository plan and rules, then adjust environment construction and public-name inspection.
Run focused Python lint/tests and the declared gate to verify the changes.
Keep the task plan and package implementation unchanged.
Changed the subprocess environment to a dictionary union and inspected runtime exports through vars(rs); Ruff, Pyright and Refurb pass. Running the full Python suite and repository gate next.
All 125 Python tests passed in 5.63 seconds; the gate has passed fixture/lint checks and workspace tests and is checking no_std and language bindings. No further code changes are needed so far.
The gate stopped at Go staticcheck because its default cache is read-only; rerunning with XDG_CACHE_HOME under target/ resolves the environment restriction without changing source or gate configuration.
The rerun has passed Rust workspace tests, documentation examples and no_std host tests; Go analysis is now using the writable cache. Awaiting the remaining gate steps.
Go analysis, race tests and cross builds passed after the cache adjustment; Perl checks are running. The two-line test fix remains the only source change.
- 2026-12-03T23:04:16Z launcher: no commit for 60 s; 270 s elapsed. Files changed so far: CHANGELOG.md, PLAN.md, README.md, docs/python.md, docs/worker-notes/demand-15dbadc8ac944734ad096f5455ced9e6.md, python/examples/example.py, python/tests/test_example.py, python/tests/test_threads.py.
All 6,667 Perl tests passed; C header, symbols and smoke checks passed. The gate is proceeding through checked examples and Python/WebAssembly checks.
Complete: both post-check findings are fixed; Ruff, Pyright and Refurb pass, and the full gate exited 0 with GATE GREEN (125 Python tests passed). Missing microcontroller and WebAssembly targets were skipped by the gate as configured.
