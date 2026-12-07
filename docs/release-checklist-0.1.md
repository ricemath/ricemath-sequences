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

- Gate step `crates.io package: file list and size`, output line: see the line below, from
  `tools/gate.sh` on this branch.
  GATE-STEP-LINE
- Extra paths in `include` (and the test that reads each): `docs/metadata.toml`
  (`tests/doc_examples.rs`, `include_str!`); `docs/validation-report.json`
  (`tests/doc_examples.rs`, `include_str!`); `docs/guide/**` (`tests/doc_examples.rs`, reads
  `docs/guide/*.md`); `docs/sverif/report.md` and `docs/sverif/dod.md` (`tests/sverif.rs`,
  `include_str!`); `tools/lint/check_lints.py` (`tests/lint_standard.rs`);
  `tools/lint/check_fn_docs.py` (`tests/fn_docs.rs`); `tools/oracle/formulas.py`,
  `tools/oracle/gen_fixtures.py` (`tests/sverif.rs`, `tests/oracle_density.rs`);
  `tools/oracle/README.md` (`tests/oracle_density.rs`).
- Trusted publishing, owner steps after the first publish by hand:
  1. crates.io, crate `ricemath-sequences`, Settings, Trusted Publishing: add repository
     `ricemath/ricemath-sequences-rust`, workflow `release.yml`, environment `crates-io`.
  2. GitHub, repository settings, Environments: add the environment `crates-io` with required
     reviewers.
  3. Later versions: push a tag `v<version>` equal to the version of `Cargo.toml`.
- Proof, run once (`cargo package --allow-dirty --offline`, then `cargo test --offline` in a copy
  of `package/ricemath-sequences-0.1.0/` in a temporary folder outside the repository):
  - `cargo package --allow-dirty --offline`, last line:
    `Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.24s`
  - `cargo test --offline` in the copy, last line: `` `--test lint_standard` `` (exit 101).
    Three tests fail for a cause that the `include` list cannot correct, and this row may not
    change a test: `given_metadata_when_checked_then_search_fields_meet_package_limits`
    (cargo writes a normalized `Cargo.toml` with a multi-line `keywords` list),
    `given_readme_and_guides_when_links_followed_then_every_file_exists` (`README.md` links to
    `docs/go.md` and other repository documents) and
    `given_repository_when_lint_self_test_runs_then_clean_and_mutated_copies_are_checked` (the
    lint self-test needs the whole workspace). Open point for the owner: `NEEDS_OWNER.json`.
