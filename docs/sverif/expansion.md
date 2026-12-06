# Expansion after release 0.1

This is a proposal for DISC-1, not a change to PLAN.md or an implementation commitment.
The five linked drafts are the first tranche. All functions remain exact, allocation-free,
dependency-free and usable without std unless the owner explicitly resolves a listed blocker.
No implementation, fixture, generator, active spec or public export changes in this row.

## Evidence and licence limits

Read: PLAN.md (scope, cuts, C1–C9 and later work), AGENTS.md, PROVENANCE.md,
docs/sverif/dod.md, all 11 spec files and src/lib.rs (public surface).
SKIPPED: sympy 1.14.0 public names and adjacent-module docstrings; no network is authorized
for this run and no upstream documentation was obtained. The earlier done-bar document also
records that sympy was unavailable. No download was attempted. No new external source was read.
The candidates below come from repository definitions and explicit plan cuts, not a claim
of a complete inventory of an upstream module. A later source review must stay within provenance.

Source and licence keys used in every table row:

- **R**: repository PLAN.md, spec/ and the mathematical definitions stated here. New original
  implementation and documentation use MIT OR Apache-2.0; mathematical definitions supply
  no copied code or data. No external text licence is asserted by this key.
- **X**: sympy **1.14.0**, **BSD-3-Clause**, as recorded in PROVENANCE.md; documentation only
  may be read, values may be called. Licence evidence is the repository entry, not a fresh
  upstream licence audit. Public names already recorded in a spec may identify an oracle;
  new upstream names and conventions remain unverified. No sympy code may be ported.
- **O**: independent generator definitions in exact Python integers; Python standard library
  math/fractions **3.14.4**, **PSF**, per PROVENANCE.md. No crate call in an oracle.
- **F**: Fiduccia (1985), *An efficient formula for linear recurrences*, already in provenance;
  paper text not read, locator missing, no code/data licence permission inferred.

No candidate uses OEIS data (CC BY-SA 4.0), including as test data. No new A-number is claimed.
Any future dataset needs its own source terms and owner check before use. No new library,
GPL/LGPL source, Numerical Recipes or Boost source is required or authorized by this proposal.

## Scope, size and common acceptance bar

Each core estimate counts medium rows, including Rust, docs, spec, independent oracle,
generated fixtures and Rust replay/property tests. A core row takes at most 40 minutes of
model writing; split at the stated boundary if needed, with separate test enhancement time.
The fixture/oracle row must be authorized separately: function rows cannot edit those paths.
For a small function, **1–2m core** means one implementation row plus, when needed, one
oracle/fixture integration row. No handwritten fixture values are permitted.

**B = +5m minimum per candidate**: separate C, wasm, Go pure, ctypes and pyo3 rows,
each including exact type/error mapping, fixtures, edge tests and docs. These are incremental
estimates assuming the binding infrastructure exists; pyo3 infrastructure is a prerequisite,
not asserted complete by D5. Larger APIs may need two rows per binding. Perl, MATLAB and Excel
surfaces mentioned in AGENTS.md require an owner coverage decision and extra rows beyond B.
No core estimate silently includes bindings. No new tools or lint exceptions for the five drafts.
All other estimates are provisional planning splits, not approval for dependencies or research.

For each later implementation, Given generated ordinary and boundary cases, When replayed in
its named Rust test file and chosen bindings, Then results equal the independent oracle exactly.
Given empty, invalid and overflow inputs, When called, Then domain checks precede arithmetic,
errors follow C3/C5, valid empty prefixes succeed and overflow leaves slice contents unspecified (C7).
Given both Uint types, When a value fits u64, Then the values agree (C1).
Given the proposed change, When checks run, Then new tests take under one minute each, no
whole-board reads or Petri changes occur, and the project gate ends with GATE GREEN.
Draft validation entries below name future Rust tests; none is claimed to exist or pass today.

## Candidates

Signatures are sketches; Error and Uint denote the current crate types. BigUint and Rational
are deliberately unresolved type placeholders, not new dependencies. C/S/A mean convenience,
sibling and adjacent. Every S entry cites the release cut and says whether its reason still holds.

| ID / kind / name and Rust signature sketch | User reason and its source | Source / licence | Oracle routes | Core size + bindings | Needs / owner |
|---|---|---|---|---|---|
| C1 / C / `lucas_into<T: Uint>(out: &mut [T]) -> Result<(), Error>` | Users building Lucas tables need the same prefix form as Fibonacci (spec/fibonacci.yaml). | R; X lucas | O recurrence, X lucas, P scalar/prefix | 1–2m + B | None; DISC-1. [Draft](proposed/lucas_into.yaml). |
| C2 / C / `binomial_row<T: Uint>(n: u32, out: &mut [T]) -> Result<(), Error>` | Pascal-row consumers avoid repeated scalar calls (spec/combinatorial.yaml row identities). | R; X binomial | O Pascal triangle, X binomial, P symmetry/sum | 1–2m + B | None; DISC-1. [Draft](proposed/binomial_row.yaml). |
| C3 / C / `linear_recurrence_into(coeffs: &[i128], init: &[i128], out: &mut [i128]) -> Result<(), Error>` | A guessed recurrence can directly generate a prefix (spec/guess.yaml and spec/linear_recurrence.yaml). | R; X linrec; F unread | O matrix powers, X linrec, P nth/prefix | 1–2m + B | None; DISC-1. [Draft](proposed/linear_recurrence_into.yaml). |
| S1 / S / `motzkin_into<T: Uint>(out: &mut [T]) -> Result<(), Error>` | Counts of paths with level steps extend Catalan-style counting (PLAN.md cut 7 named family). | R | O path enumeration, P binomial/Catalan identity | 1–2m + B | Cut 7 deferred breadth, still a scope decision; no bigint needed for bounded prefixes; DISC-1. [Draft](proposed/motzkin_into.yaml). |
| S2 / S / `schroeder_into<T: Uint>(out: &mut [T]) -> Result<(), Error>` | Large Schroeder paths add diagonal steps to the Catalan family (PLAN.md cut 7). | R | O path enumeration, P generating-function identity | 1–2m + B | Cut 7 breadth reason still holds; settle large convention; DISC-1. [Draft](proposed/schroeder_into.yaml). |
| C4 / C / `partition<T: Uint>(n: u32, work: &mut [T]) -> Result<T, Error>` | A user wanting just p(n) need not extract the end of a prefix (spec/partitions.yaml). | R; X partition | O integer partitions, X partition, P prefix | 1–2m + B | Caller still supplies n+1 workspace; DISC-1; modest benefit. |
| C5 / C / `lucas_index(x: u128) -> Option<u32>` | Membership users get the Lucas counterpart of fibonacci_index (spec/fibonacci.yaml). | R; X lucas | O enumeration, X lucas for terms, P round trip | 1–2m + B | Lucas starts nonmonotonically; return smallest index, handle initial terms; DISC-1. |
| S3 / S / `euler_zigzag_into<T: Uint>(out: &mut [T], work: &mut [T]) -> Result<(), Error>` | Alternating permutations are another named counting family (PLAN.md cut 7). | R | O permutation enumeration, P Entringer row sums | 2m + B | Cut 7 breadth still holds; choose combined odd/even convention and workspace; DISC-1. |
| S4 / S / `bernoulli_numerator(n: u32, work: &mut [i128]) -> Result<i128, Error>` | Exact coefficients need Bernoulli numerators (PLAN.md cut 7). | R | O rational generating series, P binomial identity | 2m feasibility + 2m core + B | Cut 7 still holds; rational intermediates, denominator representation and B1 sign need resolution; DISC-1. |
| S5 / S / `genocchi(n: u32, work: &mut [i128]) -> Result<i128, Error>` | A related signed family serves generating-series users (PLAN.md cut 7). | R | O exponential series, P Bernoulli relation | 2m + B after S4 | Cut 7 still holds; fix indexing/sign convention and rational-free method; DISC-1. |
| S6 / S / `prime_count(n: u64, work: &mut [u64]) -> Result<u64, Error>` | Range users need pi(n), not a generated prime list (PLAN.md cuts 2, 7). | R; X potential oracle unverified | O sieve, P consecutive-count jumps; X after review | 2m feasibility + 2m core + B | Offline/dependency restriction still holds; indexed sieve strategy, memory bound and math-prime-util approval unresolved; DISC-1 coordination. |
| S7 / S / `nth_prime_sieved(n: u64, work: &mut [u64]) -> Result<u64, Error>` | Large-index callers need less repeated primality work (PLAN.md cuts 2, 7). | R; X potential oracle unverified | O independent sieve, P count/index inversion | 2m feasibility + 2m core + B | Scale/dependency reason still holds; maximum n, performance target, workspace and relation to nth_prime; DISC-1 coordination. |
| S8 / S / `guess_holonomic(seq: &[i128], order: usize, degree: usize, out: &mut [i128], work: &mut [i128]) -> Result<Option<usize>, Error>` | Polynomial-coefficient recurrences cover sequences beyond constant coefficients (PLAN.md cut 4). | R | O rational nullspace, P held-out terms | 2m feasibility + at least 3m core + B | D1/rational linear algebra blocker still holds; bounds, normalization and rank ambiguity; DISC-1. |
| S9 / S / `fibonacci_big(n: u64, out: &mut BigUint) -> Result<(), Error>` | Users beyond fixed-width overflow need exact larger terms (PLAN.md cuts 1, 7). | R | O exact recurrence, X fibonacci, P identities | 2m design + at least 2m core + B | D1 still holds; allocation-free caller-owned limb design or approved bigint dependency; DISC-1 with catalog integer-arithmetic crate, key unavailable. |
| A1 / A / `convolve(a: &[i128], b: &[i128], out: &mut [i128]) -> Result<(), Error>` | Generating-series users multiply sequences before transforms (spec/euler_transform.yaml product definition). | R | O polynomial multiplication, P identity/commutativity | 1–2m + B | Catalog polynomial/power-series crate should own generic convolution; catalog key unavailable, owner mapping required. |
| A2 / A / `rational_series(num: &[i128], den: &[i128], out: &mut [Rational]) -> Result<(), Error>` | Users turn rational generating functions into recurrence inputs (spec/linear_recurrence.yaml characteristic polynomial). | R; F unread | O formal division, P multiply back | 2m design + 2m core + B | Catalog polynomial/power-series crate should own this; key unavailable, owner mapping and rational type required. |

## Ranked list and decisions before work starts

Rank balances immediate use, bounded implementation and unresolved dependencies. These are
recommendations only; all 16 candidates are accounted for, and only the first five have drafts.

1. **C1 lucas_into** — approve the prefix API and the separate fixture/binding rows; draft: proposed/lucas_into.yaml.
2. **C2 binomial_row** — approve exact output length and gcd-reduced arithmetic; draft: proposed/binomial_row.yaml.
3. **C3 linear_recurrence_into** — approve coefficient order and checked accumulation rule; draft: proposed/linear_recurrence_into.yaml.
4. **S1 motzkin_into** — approve bounded Motzkin prefixes as new release scope; draft: proposed/motzkin_into.yaml.
5. **S2 schroeder_into** — approve large Schroeder normalization; draft: proposed/schroeder_into.yaml.
6. **C5 lucas_index** — approve smallest-index semantics including the nonmonotone initial pair.
7. **C4 partition** — decide whether scalar convenience warrants workspace and binding overhead.
8. **S3 euler_zigzag_into** — decide indexing and work length before designing the Entringer implementation.
9. **A1 convolve** — resolve catalog owner and crate boundary before a DISC-1 wrapper is considered.
10. **S5 genocchi** — choose signs/indexing and a direct integer method or dependency on S4.
11. **S4 bernoulli_numerator** — settle B1 sign and rational intermediate overflow policy.
12. **S6 prime_count** — settle memory/performance bounds and the engine approval decision.
13. **S7 nth_prime_sieved** — settle scale target and whether this replaces or complements nth_prime.
14. **A2 rational_series** — resolve catalog owner, rational representation and denominator rules.
15. **S8 guess_holonomic** — resolve D1, coefficient normalization and evidence required for a guess.
16. **S9 fibonacci_big** — resolve D1 and caller-owned storage versus an approved dependency.
