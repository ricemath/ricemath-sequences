Read the plan and repository rules before changing the named Python documentation and tests.
Add concurrency coverage using existing replay helpers and a checked example shared with the C documentation.
Keep implementation and fixture paths unchanged; run focused lint/tests and the declared full gate.
The launcher handles commits; this session changes working files only.
Inspected the replay helpers, C example, and gate; the existing Python gate discovers the two new tests automatically.
Added failing-first tests for full-record thread equivalence, example output, required document sections, and every public export; building the C library for the initial run.
The document tests fail as expected before docs/python.md exists. Thread coverage is running; adapted tests to all-rule ruff without suppressions and added the C-format example.
- 2026-12-03T22:52:05Z launcher: no commit for 60 s; 180 s elapsed. Files changed so far: docs/worker-notes/demand-15dbadc8ac944734ad096f5455ced9e6.md, python/examples/example.py, python/tests/test_example.py, python/tests/test_threads.py.
