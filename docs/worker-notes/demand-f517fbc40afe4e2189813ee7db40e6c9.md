# Worker notes: SEQ-SVERIF-FIX-R2-4-BINDING-FRESH-REPLAY
Plan: add a fresh-point replay test to capi/tests/replay.rs reading tests/sverif/generated/fresh_points.tsv,
call the C functions per row, compare to O column or error kind. Then update docs/sverif/report.md:
D5.7 yes with test name, and per surface (Go, wasm, Python) list unchecked D5 statements with reasons.
Why: finding F2 says the fresh TSV is not replayed by the bindings.
- 06:22 added text output to call! and fresh_points_through_c_equal_oracle; running it next
