# Guidance for Claude in this repository

Read [AGENTS.md](AGENTS.md) first. It holds the source denylist, the OEIS data rule, the fixture
rule, the one-file-set-per-row rule, the lint standard and the citation rule. They apply to every
task here and override convenience.

Short form: never type a fixture value; never copy OEIS data, text or b-files (A-numbers as
references only); never read Numerical Recipes, GSL, PARI/GP, FLINT or other GPL/LGPL code; every
result is exact and an overflow is `Error::Overflow`; a function row edits only its own module, test
and spec files; put a new file in a folder, never in the repository root; use `#[expect]` with a
reason, never `#[allow]`; never write a citation locator you did not read; this repository has no
Python tests (prove each criterion with Rust tests); do not publish or push; keep `tools/gate.sh`
green (`GATE GREEN`).
