Status: draft for the owner. Not posted.

# Announcement of the Blood port of ricemath-sequences: draft

This file is a draft for the owner. Nothing in it was posted, sent or submitted. No account was made, and no login was made to any site.

Before a post, the owner checks:

- The repository is public.
- The tag or commit of the install line exists. Replace `FULL_COMMIT_SHA` in the install line with a full commit (40 lower-case hex digits), or with a tag that `git tag -l` shows and that holds the package. Replace `TAG-OR-COMMIT` in the texts with the same value.
- The rules of each venue were read again on the day of the post.
- The Blood version of the text is still the tested one (Blood 0.0.25, per `blood/README.md`).

## Venues

Status of this run: the run was offline. No web page was read in this run. Every venue below is therefore marked `not read in this run`. No link and no rule of a venue is written here as a fact.

### Venue 1: the Blood project

- Name: the Blood project (https://github.com/anomalyco/blood). Named by the task as the source to read.
- Link: https://github.com/anomalyco/blood
- What it is: the project of the Blood language.
- Who may post: not read in this run.
- Posting rules: not read in this run.
- Account needed: not read in this run.
- Form wanted (length, title, tags): not read in this run.
- Date the page was read: not read in this run.

### Venue 2: Blood project discussions, chat or forum

- Name: not read in this run. The task names these only as places to look for on the Blood project pages.
- Link: not read in this run.
- What it is: not read in this run.
- Who may post: not read in this run.
- Posting rules: not read in this run.
- Account needed: not read in this run.
- Form wanted (length, title, tags): not read in this run.
- Date the page was read: not read in this run.

### Venue 3: a general place for news of programming languages

- Not added. The rule of the task adds such a place only when a page of the Blood project names it. No such page was read in this run.

### Venue 4: the packages list of Blood

- Name: `blood guide packages`, read on this computer with Blood 0.0.25. It lists the packages of Blood itself.
- Link: none. It is a local command, not a web page.
- What it is: the guide of the Blood toolchain for packages.
- Who may post: not applicable. It is not a place to post.
- Posting rules: not applicable.
- Account needed: no.
- Form wanted: not applicable.
- Date the page was read: the date of this run, 2027-01-01.

## Texts

### Short text (at most 280 characters)

Blood programmers: ricemath_sequences is a native Blood package with 74 exact integer sequence and number functions. Pure Blood, no C, caps: []. Tested with Blood 0.0.25. Blood is pre-alpha. MIT or Apache-2.0. Report faults: github.com/ricemath/ricemath-sequences/issues

### One paragraph

ricemath_sequences is a library of exact whole-number sequences and number functions, written in Blood only. It calls no C library and no Rust library, and it asks for no host access (`caps: []`). Each of its 74 ported functions gives the same bits as the Rust library in the repository's cross-check table. Blood is pre-alpha, this package is young, and it is tested with Blood 0.0.25 only. The package is under the MIT or Apache-2.0 licence, at your option. To add it, run `blood pkg add https://github.com/ricemath/ricemath-sequences --rev FULL_COMMIT_SHA --path blood/sequences --name ricemath_sequences`. Report a fault on the issues page: https://github.com/ricemath/ricemath-sequences/issues

### Long text

Title: ricemath_sequences: exact sequences and number functions for Blood

ricemath_sequences is a library of whole-number sequences and number functions. It is written in Blood only. It calls no C library and no Rust library. It asks for no host access, so its package sets `caps: []`.

The library gives exact answers. It never rounds. When an answer does not fit the number type, the function fails with an error and gives no number. Each error has one of three kinds: invalid input, overflow, or no value.

The package has 74 public functions. Each of them is a Blood port of a function in the Rust library of the same project. Each ported function gives the same bits as the Rust library in the repository's cross-check table. Four groups of names are not in this language: the number forms that end in `_ratio`, `_i64`, `_u` and `_propagate`. They need the shared number types as a Blood package.

Blood is pre-alpha and changes often. This package is young. It is tested with Blood 0.0.25 only. Other versions are not tested.

The package is under the MIT licence or the Apache Licence 2.0, at your option.

To add the package, run this line in your Blood project, and replace FULL_COMMIT_SHA with a full commit of the repository:

blood pkg add https://github.com/ricemath/ricemath-sequences --rev FULL_COMMIT_SHA --path blood/sequences --name ricemath_sequences

Then run `blood pkg lock`. Call the functions as `ricemath_sequences.name(...)`.

To report a fault or ask a question, use the issues page: https://github.com/ricemath/ricemath-sequences/issues

## Truth list

Each statement and number in the texts, with the file of the repository that proves it (read at the head 0d8262e5):

- "native Blood package", "written in Blood only", "no C library, no Rust library", "caps: []": `blood/README.md` (the paragraph after the title, and the install section); `blood/sequences/package.blood` (`caps: []`).
- "74 public functions": `blood/PERFORMANCE.md` ("40 of the 74 public functions"); counted with `grep -rh "^pub fn" blood/sequences --include=*.blood`, which gives 74.
- "never rounds", "error, no number", "three kinds of error": `blood/README.md` (the section "How to read an error").
- "same bits as the Rust library in the tests": `examples/blood_table.rs` (the cross-check table named in `blood/PERFORMANCE.md`); per-module tests in `blood/sequences/*_tests.blood`.
- "four endings not in this language" (`_ratio`, `_i64`, `_u`, `_propagate`): `blood/README.md`, section "Not in this language".
- "pre-alpha, changes often, not for production use": `blood/README.md`, the line after the title, and `README.md` line 3 (the Blood line).
- "tested with Blood 0.0.25 only": `blood/README.md` (the line after the title and the install section); `blood 0.0.25` from `blood --version` on this computer.
- "package is young": a statement of this draft, not a measured fact. The owner may keep or drop it.
- "MIT or Apache-2.0, at your option": `README.md` (the copyright line near the end), `LICENSE-MIT`, `LICENSE-APACHE`.
- install line: identical to the install line of `blood/README.md` (the install section).
- issues page: `README.md` (line 1941, "Report a problem or ask a question").
- no speed number: none is written. `blood/PERFORMANCE.md` states that no speed change is retained yet.
- no tag or release named: the tags of the repository (`git tag -l`) are `c-v0.1.2`, `go/v0.1.2`, `py-v0.1.1`, `py-v0.1.2`, `v0.1.0`, `v0.1.1`. None is a Blood package tag. The install line uses a commit, written as FULL_COMMIT_SHA, and the texts use TAG-OR-COMMIT where a tag or commit is named.
