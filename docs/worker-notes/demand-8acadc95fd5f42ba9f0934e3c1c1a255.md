I will add the exact-number lexer and its in-memory self-test before enabling the scoped gate step.
I will preserve library sources, fixtures, tests, and lint configuration, and record only passing hand-written Rust files in the scope.
I will run focused self-tests, scope checks, and the configured Python lint; the factory runs the full gate.
The in-memory acceptance cases now fail on the unimplemented checker as expected; the tracked source inventory has 17 hand-written Rust files. Next I will implement token masking and exact rational validation.
The required self-test and all-rules Ruff check pass. The scope check passes all 17 hand-written Rust files without source changes; the three-line gate step, owner-rule append, documentation, and changelog are written.
Correction to the prior scope statement: its first run found a lexer bug treating the e in usize as an exponent. I added suffixed-integer regressions and fixed exponent detection; the rerun now passes all 17 files and the self-test and Ruff checks.
Expanded self-tests cover byte and raw strings, character escapes, hidden marks and cfg lines, block closure, and suffixed integers. Focused CLI checks pass for rounded-fraction rejection at the correct line, fraction recovery, and missing or directory scope entries; the gate part runs both checks successfully.
