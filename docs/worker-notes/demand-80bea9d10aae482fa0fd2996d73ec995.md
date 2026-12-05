Implement revision 1 release files and CI setup within the named paths.
Keep citation owner fields blank; test rejection of filled DOI fields.
Run prerequisite tests and the declared gate; preserve the task plan.
Read repository rules and existing prerequisite tests; CI and Zenodo files are absent.
The gate also requires Octave and MISS_HIT; setup will cover these prerequisites.
New release tests failed first because Zenodo metadata was missing; added metadata, CI, setup, and the standard-library gate step.
All 54 prerequisite tests passed; the full gate passed release validation and clippy.
Added edge cases for malformed metadata, explicit empty fields, and CI triggers and ordered steps.
Expanded Node suite and shell syntax checks are running; the full gate passed Rust tests and reached no_std validation.
All 61 Node tests and shell syntax checks pass; reviewed the base diff: only requested release paths plus the mandatory worker note, below 400 added lines.
Gate stopped at Go staticcheck because its home cache is read-only; rerun with XDG_CACHE_HOME in a temporary writable directory.
Rerun uses a writable temporary cache and passed all 61 prerequisite tests; runner installation is syntax-checked but not executed locally because downloads are disallowed.
Temporary cache resolved the environment failure; Go staticcheck and golangci-lint pass with zero issues. Waiting for race and binding checks.
- 2026-12-05T00:34:50Z launcher: no commit for 60 s; 335 s elapsed. Files changed so far: .github/workflows/ci.yml, .github/workflows/gate-prerequisites.mjs, .github/workflows/gate-setup.sh, .zenodo.json, docs/worker-notes/demand-80bea9d10aae482fa0fd2996d73ec995.md, tools/gate.sh.
Go race step remains running without failure output; waiting for the full gate to finish.
Go race tests pass (44.296 seconds); cross-platform Go builds are running. No repository code changes were needed for the cache issue.
Go cross builds passed; Perl syntax and critic checks passed. Remaining gate steps cover Perl tests and the C, Python, WebAssembly, and MATLAB bindings.
Perl passed 6667 tests; C smoke passed 766 checks. Python binding lint and formatting passed; binding tests are running.
Completed: full gate exited 0 with final line GATE GREEN using a temporary writable cache; 61 prerequisite tests pass. CI setup downloads remain unexecuted locally under the network restriction.
