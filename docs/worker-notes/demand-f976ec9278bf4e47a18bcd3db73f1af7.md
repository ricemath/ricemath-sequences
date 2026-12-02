Reduce the existing Go replay and arithmetic port to the 400-line task budget.
Preserve exact integer replay, arithmetic behavior, and the existing coverage.
Inspect the current checkout and use shared helpers to remove repetition.
Run focused race tests and the declared project gate; leave git writes to the launcher.
Inspection found 747 lines; began consolidating replay diagnostics and shared validation while retaining behavior.
Focused race tests passed, including 1e-6 and 2^-40 perturbation guards; simplifying replay comparison and table-driven test setup next.
- 2026-12-02T18:31:19Z launcher: no commit for 60 s; 240 s elapsed. Files changed so far: docs/worker-notes/demand-f976ec9278bf4e47a18bcd3db73f1af7.md, go/arith.go, go/arith_test.go, go/arithmetic.go, go/arithmetic_test.go, go/replay_test.go.
Reused fixture.Table rows directly, removing duplicate replay row objects; retained output-shape and error-name guards.
Full Go race suite passed after removing duplicate row storage. Consolidated seven replay cases and zero-domain checks into tables.
Gate passed Rust checks but stopped on gofumpt formatting of arithmetic.go; applied formatter before continuing. Current Go file total is 696 physical lines.
Lint caught replay complexity 21; made expected error status explicit to restore the complexity limit. Redirecting lint cache to writable /tmp for the gate.
Replay now tracks expected error status explicitly; this distinguishes error tokens from successful text values while reducing complexity. Awaiting the complete gate result.
Redirected staticcheck cache as well; restored route-X counting and worst-error calculation for failed value rows after reviewing the consolidated replay path.
Final verification: full gate ended GATE GREEN; latest replay changes also passed golangci-lint and all Go race tests. Perturbations 1e-6 and 2^-40 were rejected. Budget remains unmet: 704 physical / 642 nonblank Go lines versus 400; result is partial.
