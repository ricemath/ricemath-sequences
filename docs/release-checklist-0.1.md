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

## crates.io package

- Gate step `crates.io package: file list and size`, output line:
  `crates.io package: 43 files, archive 193919 bytes`
- Extra paths in `include` (the tuple `EXTRA` of the gate step): none.
- Left out of the package (entries `!/tests/<file>.rs` at the end of `include`, owner answer of
  2026-12-07: the package holds the tests of the crate's functions, not the tests of the
  repository). Each one fails in the copy of the packed folder:
  - `tests/doc_examples.rs`: reads `docs/metadata.toml`, `docs/validation-report.json` and
    `docs/guide/` with `include_str!`, follows the links of `README.md` to repository documents
    and checks the `Cargo.toml` that cargo rewrites. It does not build.
  - `tests/sverif.rs`: reads `docs/sverif/report.md` and `docs/sverif/dod.md` with
    `include_str!` and runs `tools/oracle/`. It does not build.
  - `tests/fn_docs.rs`: runs `tools/lint/check_fn_docs.py`. Its tests fail.
  - `tests/lint_standard.rs`: runs `tools/lint/check_lints.py` on the whole workspace. Its
    tests fail.
  - `tests/oracle_density.rs`: runs the generators in `tools/oracle/`. Its tests fail.
- Trusted publishing, owner steps after the first publish by hand:
  1. crates.io, crate `ricemath-sequences`, Settings, Trusted Publishing: add repository
     `ricemath/ricemath-sequences-rust`, workflow `release.yml`, environment `crates-io`.
  2. GitHub, repository settings, Environments: add the environment `crates-io` with required
     reviewers.
  3. Later versions: push a tag `v<version>` equal to the version of `Cargo.toml`.
- Proof, run once (`cargo package --allow-dirty --offline`, then `cargo test --offline` in a copy
  of `package/ricemath-sequences-0.1.0/` in a temporary folder outside the repository; the
  temporary folder is removed). Both pass (exit 0):
  - `cargo package --allow-dirty --offline`, last line:
    ``Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.21s``
  - `cargo test --offline` in the copy, last line:
    `all doctests ran in 0.63s; merged doctests compilation took 0.59s`
