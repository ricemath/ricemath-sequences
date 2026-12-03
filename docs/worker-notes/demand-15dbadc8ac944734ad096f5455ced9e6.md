Read the plan and repository rules before changing the named Python documentation and tests.
Add concurrency coverage using existing replay helpers and a checked example shared with the C documentation.
Keep implementation and fixture paths unchanged; run focused lint/tests and the declared full gate.
The launcher handles commits; this session changes working files only.
Inspected the replay helpers, C example, and gate; the existing Python gate discovers the two new tests automatically.
Added failing-first tests for full-record thread equivalence, example output, required document sections, and every public export; building the C library for the initial run.
The document tests fail as expected before docs/python.md exists. Thread coverage is running; adapted tests to all-rule ruff without suppressions and added the C-format example.
- 2026-12-03T22:52:05Z launcher: no commit for 60 s; 180 s elapsed. Files changed so far: docs/worker-notes/demand-15dbadc8ac944734ad096f5455ced9e6.md, python/examples/example.py, python/tests/test_example.py, python/tests/test_threads.py.
Wrote the Python API/error reference, setup and thread explanations, and captured the example output from execution. README, changelog and row table have only the requested additions; ruff check and format now pass.
All 125 Python tests passed in 5.79 s; thread replay took 4.26 s. Full tools/gate.sh is running with the required CPU limits.
Reviewed the final API tables and example capture; only named task paths and the required worker note were changed. The full gate has passed lint and is progressing through Rust tests.
The gate passed Rust/C tests, documentation examples, validation report equality and host no_std checks; the microcontroller target is unavailable and was skipped by the gate. Waiting on language-port and binding checks.
Full gate stopped at Go staticcheck because its default cache directory is read-only. Rerunning the unchanged gate with XDG_CACHE_HOME set to a writable /tmp cache.
The rerun again passed core, C, documentation and no_std checks and has reached Go with the writable cache override; no source changes were needed for the environment failure.
Go staticcheck and golangci-lint passed with zero issues after the cache override. The gate is running the existing Go race tests; all new Python checks already pass.
Go race tests passed (53.078 s), and the benchmark pass is green. The gate has advanced to its existing cross-platform Go builds.
Go cross-platform builds passed. The gate is now checking Perl syntax, documentation and lint before the final C/Python/WebAssembly stages.
- 2026-12-03T22:59:07Z launcher: no commit for 60 s; 601 s elapsed. Files changed so far: CHANGELOG.md, PLAN.md, README.md, docs/python.md, docs/worker-notes/demand-15dbadc8ac944734ad096f5455ced9e6.md, python/examples/example.py, python/tests/test_example.py, python/tests/test_threads.py.
All 6667 Perl tests passed, along with C header/export checks, 766 C smoke checks and both C example link modes. Gate Python lint passed and its pytest step is finishing.
Completed: unchanged tools/gate.sh exited 0 with final line GATE GREEN using a writable XDG cache. Gate pytest passed all 125 tests in 6.46 s; unavailable microcontroller and WebAssembly targets were skipped. All requested files are complete; commits are left to the launcher.
