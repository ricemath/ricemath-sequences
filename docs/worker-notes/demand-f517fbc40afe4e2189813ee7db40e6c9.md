# Worker notes: SEQ-SVERIF-FIX-R2-4-BINDING-FRESH-REPLAY
Plan: add a fresh-point replay test to capi/tests/replay.rs reading tests/sverif/generated/fresh_points.tsv,
call the C functions per row, compare to O column or error kind. Then update docs/sverif/report.md:
D5.7 yes with test name, and per surface (Go, wasm, Python) list unchecked D5 statements with reasons.
Why: finding F2 says the fresh TSV is not replayed by the bindings.
- 06:22 added text output to call! and fresh_points_through_c_equal_oracle; running it next
- 06:23 C fresh test passes (7 passed); report D5.7 yes and D5.8-D5.21 reasons per surface; running gate next
- 2026-12-07T06:24:15Z launcher: no commit for 60 s; 182 s elapsed. Files changed so far: capi/tests/replay.rs, docs/sverif/report.md, docs/worker-notes/demand-f517fbc40afe4e2189813ee7db40e6c9.md.
- 2026-12-07T06:25:17Z launcher: no commit for 60 s; 243 s elapsed. Files changed so far: capi/tests/replay.rs, docs/sverif/report.md, docs/worker-notes/demand-f517fbc40afe4e2189813ee7db40e6c9.md.
- 2026-12-07T06:26:18Z launcher: no commit for 60 s; 304 s elapsed. Files changed so far: capi/tests/replay.rs, docs/sverif/report.md, docs/worker-notes/demand-f517fbc40afe4e2189813ee7db40e6c9.md.
- 2026-12-07T06:27:18Z launcher: no commit for 60 s; 365 s elapsed. Files changed so far: capi/tests/replay.rs, docs/sverif/report.md, docs/worker-notes/demand-f517fbc40afe4e2189813ee7db40e6c9.md.
- 2026-12-07T06:28:19Z launcher: no commit for 60 s; 426 s elapsed. Files changed so far: capi/tests/replay.rs, docs/sverif/report.md, docs/worker-notes/demand-f517fbc40afe4e2189813ee7db40e6c9.md.
- 2026-12-07T06:29:22Z launcher: no commit for 61 s; 488 s elapsed. Files changed so far: capi/tests/replay.rs, docs/sverif/report.md, docs/worker-notes/demand-f517fbc40afe4e2189813ee7db40e6c9.md.
- 2026-12-07T06:30:24Z launcher: no commit for 60 s; 550 s elapsed. Files changed so far: capi/tests/replay.rs, docs/sverif/report.md, docs/worker-notes/demand-f517fbc40afe4e2189813ee7db40e6c9.md.
- 2026-12-07T06:31:24Z launcher: no commit for 60 s; 611 s elapsed. Files changed so far: capi/tests/replay.rs, docs/sverif/report.md, docs/worker-notes/demand-f517fbc40afe4e2189813ee7db40e6c9.md.
- 2026-12-07T06:32:25Z launcher: no commit for 60 s; 672 s elapsed. Files changed so far: capi/tests/replay.rs, docs/sverif/report.md, docs/worker-notes/demand-f517fbc40afe4e2189813ee7db40e6c9.md.
- 06:33 cargo fmt applied; gate rerun in progress
- 2026-12-07T06:34:26Z launcher: no commit for 60 s; 792 s elapsed. Files changed so far: capi/tests/replay.rs, docs/sverif/report.md, docs/worker-notes/demand-f517fbc40afe4e2189813ee7db40e6c9.md.
- 2026-12-07T06:35:28Z launcher: no commit for 61 s; 854 s elapsed. Files changed so far: capi/tests/replay.rs, docs/sverif/report.md, docs/worker-notes/demand-f517fbc40afe4e2189813ee7db40e6c9.md.
- 06:36 gate exit 0, last line GATE GREEN. Done.
