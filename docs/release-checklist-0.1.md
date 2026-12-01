# Release checklist 0.1 (for the owner)

The factory published nothing: no upload, no tag, no push. The crate has `publish = false`.

## Steps for the first publish

1. In `Cargo.toml` remove the line `publish = false` and its guard comment. Commit the change
   (`cargo publish` refuses a work tree with uncommitted changes).
2. Run `tools/gate.sh`. The last line must be `GATE GREEN`.
3. Run `cargo package --offline --locked --list` and compare it with the list below.
4. Run `cargo publish --dry-run`.
5. Run `cargo publish`. A published version cannot be replaced.
6. Make the tag `v0.1.0` on the published commit: `git tag v0.1.0`.

Before step 5: the heading of `CHANGELOG.md` says "not yet published" and `README.md` says that
nothing is on crates.io. Both files are in the package, so edit them in step 1 if the published text
must not say this.

## What the package holds

From `cargo package --offline --locked --list --allow-dirty` on this release preparation:

- `tests/fixtures/` **is in the package**: `tests/fixtures/MANIFEST` and `tests/fixtures/values.tsv`.
  `values.tsv` is 346528 bytes (2704 lines), uncompressed. The owner decides if the package
  holds it. The test files need it, so leaving it out also affects the packaged tests.
- `tools/` **is in the package** (gate, checks, lint configuration and the oracle sources).
- The list also has agent and planning files (`AGENTS.md`, `CLAUDE.md`, `PLAN.md`). The owner
  decides if they stay. `Cargo.toml` has no `include` or `exclude` key.

The list leaves out `docs/worker-notes/`: those are temporary notes of the factory run. If the
output of step 3 shows such a file, remove it before the publish.

```text
.cargo/config.toml
.cargo_vcs_info.json
.gitignore
AGENTS.md
CHANGELOG.md
CITATION.cff
CLAUDE.md
Cargo.lock
Cargo.toml
Cargo.toml.orig
LICENSE-APACHE
LICENSE-MIT
NOTICE
PLAN.md
PROVENANCE.md
README.md
deny.toml
docs/release-checklist-0.1.md
docs/validation-report.json
examples/validation_report.rs
rust-toolchain.toml
spec/arithmetic.yaml
spec/berlekamp_massey.yaml
spec/combinatorial.yaml
spec/elementary.yaml
spec/euler_transform.yaml
spec/fibonacci.yaml
spec/guess.yaml
spec/linear_recurrence.yaml
spec/partitions.yaml
spec/primes.yaml
spec/transform.yaml
src/arith.rs
src/arithmetic.rs
src/berlekamp_massey.rs
src/combinatorial.rs
src/elementary.rs
src/error.rs
src/euler_transform.rs
src/fibonacci.rs
src/guess.rs
src/lib.rs
src/linear_recurrence.rs
src/partitions.rs
src/primes.rs
src/transform.rs
src/uint.rs
tests/arithmetic.rs
tests/berlekamp_massey.rs
tests/combinatorial.rs
tests/common/mod.rs
tests/elementary.rs
tests/euler_transform.rs
tests/fibonacci.rs
tests/fixtures/MANIFEST
tests/fixtures/values.tsv
tests/guess.rs
tests/linear_recurrence.rs
tests/partitions.rs
tests/primes.rs
tests/replay_guard.rs
tests/transform.rs
tools/check_fixtures.py
tools/check_specs.py
tools/gate.sh
tools/lint/baseline.txt
tools/lint/check_lints.py
tools/lint/clang-tidy.yaml
tools/lint/clippy.toml
tools/lint/ruff-baseline.toml
tools/lint/ruff.toml
tools/lint/tsconfig.lint.json
tools/oracle/README.md
tools/oracle/formulas.py
tools/oracle/gen_fixtures.py
```

## Open points

From "Not measured or not done in the seed" in `PLAN.md`, and the cuts of the slice:

- The OEIS A-numbers are named from memory and were not checked against the OEIS.
- Owner decision D1 (bigint): 0.1 has no bigint; a larger result is `Error::Overflow`.
- No route X for Berlekamp-Massey (sympy stalled on some rows), the transforms and the figurate
  numbers; route S checks them.
- No speed measurement. `nth_prime` walks the numbers with the primality test.
- The MSRV (1.85) is declared and linted, but there was no build with a 1.85 toolchain.
- No CI workflow file: adding one is an owner step.
