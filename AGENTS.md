# AGENTS.md: rules for every agent and person working in this repository

`CLAUDE.md` points here. Read `PLAN.md` first (scope, design points C1 to C9, rows).

## 1. Sources (provenance)

1. Read only the sources in `PROVENANCE.md` (today: sympy for route X, called for values only; no
   text source was read for the algorithms). To add a source: check its licence, then add a row to
   `PROVENANCE.md` first.
2. **Source denylist. Do not read, download, run or copy:** Numerical Recipes (any edition, book code
   or text), GSL, PARI/GP, FLINT, GMP and any other GPL or LGPL code. Owner decision of 2026-12-25. Use only public academic papers, government publications, and open source works whose licence fits MIT OR Apache-2.0. Do not read or use a paid standard (ISO, IEC, ASTM and others), a draft or a copy of one, or code with a licence that conflicts with MIT or Apache-2.0. Trace each formula and number to a source that was read; a number from memory is not a source. A free paper gives us the formula, not the right to copy its text, tables or figures.
   A new public function comes with its entry in `docs/bibliography/functions.toml` and its method
   section in `docs/methods/` (form in `docs/bibliography/README.md`); `tools/bibliography.py --check`
   fails without them.
3. **OEIS data.** The OEIS is under CC BY-SA 4.0. Do not copy b-files, sequence data, comments,
   formulas or programs of the OEIS into this repository, and do not use them as test data. An
   A-number may be named as a reference. Every value in the tests is computed from the definition by
   the generator (`tools/oracle/`).
4. No upstream code is ported. Write the Rust code new from the definitions and the method in the
   stub doc. The plan row names `math-prime-util` as a base: this crate does not depend on it and
   does not copy it; it has its own small primality test and factorization (`src/arith.rs`).
5. Dependencies of the library: the shared number crate (alias `num_core`), from the checked copy in
   `vendor/generated/num-core/`. No other dependency, no dev-dependency and no other ricemath crate
   without the owner's approval.
6. Code and comments name no build box, no person other than the copyright holder and the authors of
   cited sources, and no development branch.

## 2. Fixture rule

1. The fixture `tests/fixtures/values.tsv` is made by `tools/oracle/gen_fixtures.py` from the
   definitions in `tools/oracle/formulas.py`. Never type a fixture value.
2. Rows may not change `tests/fixtures/`, `tools/` or `tests/common/`. If a fixture row looks wrong,
   report it in the commit message as `PLAN.md` ("Fixture rule for the rows") says. Do not "fix" the
   fixture to make a test pass.
3. `tests/fixtures/MANIFEST` holds the sha256 of the fixture and of the generator sources.
   `tools/check_fixtures.py` (standard library, in the gate) finds a hand edit.
4. A validation route must not call the code under test. Route O (the definition in exact Python
   integers), route S (a second exact route) and route X (sympy) share no code with the crate. Route P
   is in the test file of each function.
5. Every value is an exact integer: there is no tolerance. The header of the fixture names the
   generator, its version, the Python and sympy versions and the date.
6. The generator needs sympy (system Python). The gate does not run it and needs none of it.

## 3. One file set per row

1. A function row edits only its own module file (`src/<module>.rs`), creates its own test file
   (`tests/<module>.rs`) and edits its own spec file (`spec/<module>.yaml`). It adds nothing to
   `src/lib.rs`, `src/error.rs`, `src/uint.rs`, `src/arith.rs`, `src/fibonacci.rs`, `tests/common/`,
   `tools/`, `README.md`, `PLAN.md` or `Cargo.toml`. It may call the crate-internal helpers of those
   files and the functions of the modules that its row depends on.
2. The stub module doc gives the signatures, the input rules, the overflow rule and the method. Keep
   them exactly: the fixture rows were made for them.
3. When the functions of a spec exist, set `status: implemented` in it. `tools/check_specs.py`
   checks this.
4. A row adds at most 800 lines outside `tests/fixtures/` and at most 3 new files. No `unsafe`, no
   `todo!()`, no `unimplemented!()`, no allocation in `src/`. Exception: the crates `capi/` (the C library) and `wasm/` (the WebAssembly module) use `unsafe` only at the C or WebAssembly boundary, each time with a `// SAFETY:` comment; the core crate keeps `#![forbid(unsafe_code)]`.
5. A row puts each new file in a folder (`src/`, `tests/`, `spec/`, `docs/`, `examples/`). A new file
   in the repository root is not saved by the factory. Every root file of release 0.1 is in the seed.
6. A file that `tools/gate.sh` compares (for example `docs/validation-report.json`) is committed by
   the row that makes it.
7. Start with the failing test. A new test must fail without the code of its row.
8. Every test file starts with a `//!` line, then `mod common;`, and calls `common::replay`:
   `tests/common/` is used by `replay`, so there is no dead code and no lint exception.
9. This repository has no Python tests. Prove each criterion of a row with Rust tests.
10. The folders `kotlin/`, `php/`, `swift/` and `vb/` each have their package, their tests, their page and their own `gate.sh`. A task of one language changes only its folder and its generator in `tools/`.

## 4. Lint standard v1

This crate follows lint standard v1 (`tools/lint/`). New code passes it, and no row weakens
`tools/lint/` or the lint tables of `Cargo.toml`.

1. The lint tables of the root `Cargo.toml` are fixed; the package has `[lints] workspace = true`.
2. An exception is `#[expect(<lint>, reason = "...")]` only, never `#[allow(...)]`. The seed has none
   (`tools/lint/baseline.txt` holds only its header). A row does not add one: it writes code that
   passes, because `tools/lint/` is not in the file set of a row.
3. The baseline only shrinks. `tools/lint/check_lints.py` (in the gate) checks all of this.
4. No slice indexing in `src/` (`indexing_slicing`): use iterators, `get`, `get_mut`,
   `split_at_mut`, `chunks_exact`.
5. Integer casts: no `as` that can lose a value (`cast_possible_truncation` and the other pedantic
   cast lints): use `From`, `try_from` and the checked operations.

## 5. Citation rule

1. A citation has a source, a locator and a `read` value: `direct` (the author of the spec read it),
   `via` (taken from another source, named in `via`) or `none` (no source text was read).
2. Never write an equation number, page, section, table, DOI or locator that you did not read. A
   missing locator is written `missing`. In the seed every citation is `read: none`. The OEIS
   A-numbers in the docs and specs are named from memory and were not checked against the OEIS (no
   network in the seed session).

## 6. Quality rules

1. Rust API Guidelines, `rustfmt`, `clippy` with warnings as errors, standard names and layout.
2. The crate is `no_std` without the default feature `std`. It allocates nothing: a function that
   makes a sequence fills a slice of the caller. It has no dependency.
3. Every result is exact. A result that does not fit is `Error::Overflow`, never a wrapped or
   saturated value. Use the checked operations (`checked_add`, `checked_mul`, ...) on every step that
   the overflow rule of the stub doc names.
4. Every public function has a spec in `spec/` with the routes O and P (and X where sympy has the
   function), all tested through `tests/common/` and the test file of the spec.
5. `tools/gate.sh` must end with the line `GATE GREEN` before you hand work in. It runs cargo
   `--offline --locked` and checks all required programs, modules and Rust targets before
   running its steps. Missing prerequisites print `MISSING TOOL: name` and exit 1.
6. Keep builds small and CPU-limited: `nice -n 10`, `-j 2` (the gate does this). Run no other
   project's tests.
7. Do not publish, push, or create remote repositories. The owner does the first publish.
8. The Go module `go/` ports the public API with the Go standard library only (no `require`, no `go.sum`); Go rows edit only `go/` (the document row also `docs/go.md` and `README.md`), may add up to 6 new files, keep the Go steps of `tools/gate.sh` green, write a lint exception only as `//nolint:<linter> // reason`, and write `T(x*y) + z` where a product feeds a sum.
8a. The Java binding `java/` calls the C library with the Foreign Function and Memory API (no JNI, no third-party package); Java rows edit only `java/`, keep the Java step of `tools/gate.sh` green (`javac -Xlint:all -Werror`, plain-main tests, `javadoc -Xdoclint:all`), and may add up to 30 new files.
9. The Perl dist `perl/` (Math::RiceMath::Sequences) is a pure-Perl port with no runtime dependency outside the Perl core (tests use Test2::V0); Perl rows edit only `perl/` (the document row also `docs/perl.md` and `README.md`), add at most 6 new files, keep the Perl steps of `tools/gate.sh` green, and write a lint exception only as `## no critic (Policy::Name) -- reason`.

10. The MATLAB/Octave functions (`ricemath.sequences`) call the C library through one MEX gateway; `tools/matlab/gen_mex.py` writes `matlab/generated/` (never edit it by hand; a row that changes the C header reruns it); MATLAB rows edit only `matlab/` and that generator (the document row also `docs/matlab.md` and `README.md`), add at most 6 new files, keep the MATLAB steps of `tools/gate.sh` green, and write a lint exception only as `%| pragma Justify(mh_metric, "<metric>", "<reason>");` or `% mh:ignore_style -- <reason>`.

11. The Excel add-in `excel/` holds Office.js custom functions over the wasm wrapper (erasable TypeScript, no runtime dependency, namespace `SEQUENCES`); Excel rows edit only `excel/` (the document row also `docs/excel.md` and `README.md`), add at most 6 new files, keep every file prettier clean and the Excel steps of `tools/gate.sh` green, never run `npm install` in the gate, and write a lint exception only as `// eslint-disable-next-line <rule> -- <reason>`.

13. The Ada crate `ada/` (Alire crate `ricemath_sequences`, Ada 2022, generic over `type Real is digits <>`) returns errors as values, never as exceptions; Ada rows edit only `ada/` (the document row also `docs/ada.md` and `README.md`), never edit the Ada steps of `tools/gate.sh`, keep each subprogram at most 80 lines, keep those steps green (a missing tool fails the gate with its name), and write a lint exception only as `pragma Warnings (Off, "<text>"); --  reason` or `pragma Annotate (GNATcheck, Exempt_On, "<rule>", "<reason>")`, with the reason on the same pragma.

## 7. Where things are

| Path | Content |
|---|---|
| `PLAN.md` | Scope, design points, routes, rows, later work |
| `src/error.rs`, `src/uint.rs`, `src/arith.rs` | The shared API: the error type and input helpers, the output trait `Uint`, the crate-internal integer helpers (`gcd`, `isqrt`, `mul_mod`, `pow_mod`, `checked_mul_div`, `is_prime`, `factor`) (seed; rows do not edit) |
| `src/fibonacci.rs` | The complete seed module (Fibonacci and Lucas numbers): the model of a row |
| `src/<module>.rs` | One module per row; the stub doc names its row, signatures, rules and method |
| `tests/common/` | Fixture reader and replay helper (seed; rows do not edit) |
| `tests/fixtures/` | Generated reference values and their MANIFEST |
| `tools/oracle/` | The oracle formulas (exact Python, sympy) and the fixture generator |
| `tools/lint/` | Lint standard v1: configuration, baseline and `check_lints.py` |
| `spec/` | One spec per function module |
| `docs/` | Generated reports (made by rows) |

## C library error details

The last argument is a caller-owned error detail pointer; null is allowed.
The fixed kind, kind-name and version functions have no detail argument.
`Fault` describes an error; `finish` writes its detail once, or zeros on success.
Write outputs only on success, before writing the detail and returning the code.
The field is the core argument name, or the C argument name for a null pointer.
No error state is stored by the library.

## Number forms

Each public function with real numbers has the forms `name` (`f64`), `name_f32`, `name_u` (measured numbers) and `name_ratio` (integers of 32 and 64 bits and exact ratios). `tools/gen_number_forms.py --write MODULE` writes `name_f32` and `name_ratio` to `src/generated/` and the list to `docs/number-forms/MODULE.tsv`. Edit only the columns formula, example and reason of that list. Never edit a generated file. When you change a public function, run `--write` for its module, then `--join` when `docs/number-forms.tsv` exists.

12. The XLL `excel-xll/` is C over the static library of `capi/` with its own Excel C API declarations (`excel-xll/src/xll_abi.h`); never add, read or copy a Microsoft SDK file; XLL rows edit only `excel-xll/` (the document row also `docs/excel-xll.md` and `README.md`), add at most 6 new files, keep the XLL steps of `tools/gate.sh` green, and write a lint exception only as `// NOLINT(<check>): <reason>` or `// cppcheck-suppress <id> ; <reason>`.

## One file for each writer

`tools/language_gaps/LANGUAGE.txt`: change only the file of your language, with
`python3 -I tools/check_language_functions.py --write`.
After a merge conflict in `tools/language_gaps.txt` or in this folder: take the version of the base
(when the base does not have the file, `git rm` it), then run the same command.
Never join both sides: this brings back lines of finished functions.

Many tasks run side by side, and two tasks never write the same file. The folder NAME.d/ makes the file NAME.EXT:
`python3 -I tools/parts.py --write` joins `_frame.EXT` and the parts. Run it before you read a joined file or run a tool alone.
Never commit a joined file and never change a `_frame` file: write your own part. WRITER is the name of your module or language;
a later task for the same module uses the last part of its own task name. A part that says the same key as the frame replaces it.

| For | Your file |
|---|---|
| a source that was read | `PROVENANCE.d/WRITER.KEY.md` (one table row) and `docs/bibliography/works.d/WRITER.KEY.toml` |
| a remark on the sources | `PROVENANCE.d/WRITER.md` |
| the change log | `CHANGELOG.d/WRITER.md` (lines that start with `- `) |
| the register of the functions | `docs/bibliography/functions.d/WRITER.toml` |
| a function with no source | `docs/missing-citations.d/WRITER.txt` (`name<TAB>reason`; `-name` removes a line of another file) |
| lint exceptions | `tools/lint/baseline.d/WRITER.txt` (`PATH COUNT`; `-PATH` removes a line) |
| a gate step | `tools/gate.d/NN-WRITER.sh` |
| the rules of a language folder | `AGENTS.md` in that folder |

A function cites only works of its own WRITER, of `seed` or of the frame. When another module has the source already, write your
own file with the same KEY; the join keeps one. src/lib.rs, Cargo.toml, Cargo.lock, README.md, the pages in docs/ and this file have no part: only a
task whose text names the file changes it, and two such tasks never run at the same time. A task for a new module needs a task
before it that adds the empty module to src/lib.rs.
After a merge of the base that stops in a joined file or in a `_frame` file: take the side of the base (a joined file is not in
git), and put the lines that your branch added into your own part. In src/MODULE.rs of your module take the side of your branch.

A Rust test that reads a joined file gets the text at run time from `python3 -I tools/parts.py --show NAME` (`std::process::Command`, `current_dir` is `CARGO_MANIFEST_DIR`); it uses no `include_str!` and no `read_to_string` of a joined file, because `cargo test --offline` must pass in a fresh clone where `tools/parts.py --write` never ran.
In the files of tools/exact_scope.txt an exact number is a fraction of two integers, never rounded decimal text; `tools/check_exact_numbers.py` stops the gate on each other decimal literal.
A task that adds a source file with new functions adds its path to tools/exact_scope.txt.
