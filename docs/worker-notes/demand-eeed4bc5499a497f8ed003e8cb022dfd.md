# SEQ-LINEAR-RECURRENCE-TERMS

Implement `linear_recurrence_nth` (exact i128, step the last L terms) and `linear_recurrence_nth_mod` (Fiduccia polynomial power) in `src/linear_recurrence.rs`, matching the stub doc and `spec/linear_recurrence.yaml`.

Write `tests/linear_recurrence.rs` first (replay plus route P), then the functions, then set spec status to implemented. Edit no other file. Keep `tools/gate.sh` green.

Model: `src/fibonacci.rs` and `tests/fibonacci.rs` for checks, overflow, docs, and the `report` helper.

Read the stub, spec, formulas.py routes O/S, and the fixture rows. Exact form is a checked ring of L terms; mod form is Fiduccia in a 4L work buffer. Next: write the test file and the two functions.
- 2026-12-01T09:21:55Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/worker-notes/demand-eeed4bc5499a497f8ed003e8cb022dfd.md.
- 2026-12-01T09:22:55Z launcher: no commit for 60 s; 150 s elapsed. Files changed so far: docs/worker-notes/demand-eeed4bc5499a497f8ed003e8cb022dfd.md.
- 2026-12-01T09:23:56Z launcher: no commit for 60 s; 210 s elapsed. Files changed so far: docs/worker-notes/demand-eeed4bc5499a497f8ed003e8cb022dfd.md.
- 2026-12-01T09:24:56Z launcher: no commit for 60 s; 270 s elapsed. Files changed so far: docs/worker-notes/demand-eeed4bc5499a497f8ed003e8cb022dfd.md.
- 2026-12-01T09:25:56Z launcher: no commit for 60 s; 330 s elapsed. Files changed so far: docs/worker-notes/demand-eeed4bc5499a497f8ed003e8cb022dfd.md.
- 2026-12-01T09:26:56Z launcher: no commit for 60 s; 391 s elapsed. Files changed so far: docs/worker-notes/demand-eeed4bc5499a497f8ed003e8cb022dfd.md.
- 2026-12-01T09:27:56Z launcher: no commit for 60 s; 451 s elapsed. Files changed so far: docs/worker-notes/demand-eeed4bc5499a497f8ed003e8cb022dfd.md.
- 2026-12-01T09:28:56Z launcher: no commit for 60 s; 511 s elapsed. Files changed so far: docs/worker-notes/demand-eeed4bc5499a497f8ed003e8cb022dfd.md.
- 2026-12-01T09:29:56Z launcher: no commit for 60 s; 571 s elapsed. Files changed so far: docs/worker-notes/demand-eeed4bc5499a497f8ed003e8cb022dfd.md.
- 2026-12-01T09:30:57Z launcher: no commit for 60 s; 631 s elapsed. Files changed so far: docs/worker-notes/demand-eeed4bc5499a497f8ed003e8cb022dfd.md.
- 2026-12-01T09:31:57Z launcher: no commit for 60 s; 691 s elapsed. Files changed so far: docs/worker-notes/demand-eeed4bc5499a497f8ed003e8cb022dfd.md.
- 2026-12-01T09:32:57Z launcher: no commit for 60 s; 751 s elapsed. Files changed so far: docs/worker-notes/demand-eeed4bc5499a497f8ed003e8cb022dfd.md.
- 2026-12-01T09:33:57Z launcher: no commit for 60 s; 812 s elapsed. Files changed so far: docs/worker-notes/demand-eeed4bc5499a497f8ed003e8cb022dfd.md.
- 2026-12-01T09:34:57Z launcher: no commit for 60 s; 872 s elapsed. Files changed so far: docs/worker-notes/demand-eeed4bc5499a497f8ed003e8cb022dfd.md.
