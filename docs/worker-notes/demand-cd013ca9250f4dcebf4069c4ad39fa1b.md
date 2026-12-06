Fix the two reported generator FURB113 findings using code.extend.
Read repository scope and provenance before editing.
Keep generated output unchanged and validate with the project gate.
Replaced both reported append sequences with tuple-based extend; generator --check and diff whitespace check passed. Full gate is running.
Refurb passed. Gate stopped at staticcheck because its default cache is read-only; rerun uses writable /tmp caches. Corrected generator string indentation for repository formatter.
Repository-configured formatter and generator freshness checks pass; direct refurb passes with no findings. Gate rerun is progressing through core tests.
Gate rerun passed Rust tests, documentation and no_std checks and reached Go lint with writable caches; no code changes remain.
Go lint passed with zero issues after cache relocation; gate now runs binding tests.
Go race tests passed (49.524 s); gate advanced through cross builds into Perl validation.
Perl syntax, lint and formatting checks passed; remaining gate tests continue.
Perl tests (6667), C smoke (766), Python tests (125), wasm replay (2698 rows), MATLAB generation/style/lint/metrics and MEX lint passed; Octave tests running.
Complete: both FURB113 findings fixed; direct refurb and repository formatter pass; generated files unchanged. Full gate exited 0 with last line GATE GREEN. Timed Octave suite passed in 28.588 seconds: 2698 rows, 674 errors, 38 functions, zero differences. No remaining work.
