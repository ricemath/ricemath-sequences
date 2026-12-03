Review the existing header generator and the reported static-analysis findings.
Fix only the identified typing and dictionary-merge issues while preserving generated output.
Run focused generator checks and the declared project gate; record results here.
Reproduced all eight Pyright errors and FURB173. Marked the raising helper NoReturn and replaced dictionary unpacking with union.
Pyright reports zero errors; Refurb and all-rule Ruff pass. Header generation and --check pass with no header diff. Full gate is running.
The gate passed Rust tests, no_std tests, docs and target build, then Staticcheck could not write its default cache. Rerunning with XDG_CACHE_HOME in /tmp; no project configuration changed.
Negative checks pass: an in-memory unknown export kind is rejected by name; changing a header parameter makes --check exit 1 with not current. Original header restored and check passes.
The cache override resolves Staticcheck: Go lint reports zero issues. The second full gate now runs Go race tests after passing all Rust checks again.
