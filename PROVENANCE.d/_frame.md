# Provenance

Sources an agent may read for this repository. Add a row here first, after a licence check.

| Source | Version | Licence | May read | Use |
|---|---|---|---|---|
| sympy | 1.14.0 | BSD-3-Clause | documentation | route X values (and route S for the primes and the factorizations), called by `tools/oracle/`; source not read |
| Python standard library (`math`, `fractions`) | 3.14.4 | PSF | documentation | routes O and S of the generator |
| OEIS (The On-Line Encyclopedia of Integer Sequences) | - | CC BY-SA 4.0 | A-numbers only | A-numbers named as references, from memory (not checked: no network); no data, b-file, text, formula or program read or copied (owner rule for this crate, stricter than plan row R4-8) |
| Massey, J. L. (1969), Shift-register synthesis and BCH decoding | as published | - | text | the Berlekamp-Massey algorithm; not read for the seed (`read: none`) |
| Fiduccia, C. M. (1985), An efficient formula for linear recurrences | as published | - | text | the n-th term mod p; not read for the seed (`read: none`) |
| `math-prime-util` (ricemath Rust port) | 1.2.0 | see its repository | not read | named by the plan row DISC-1 as a base; not a dependency, no code read or copied |
| oracle venv packages (fluids, ht, gsw, acoustics, miepython, scipy, mpmath, numpy) | - | - | not used | no route of this crate uses them |
<!-- parts -->

The Rust code is written new from the mathematical definitions: the recurrences and generating
functions of the sequences, the coin-change products for the partition numbers, the strong
probable-prime test with the 12 prime bases 2 to 37, Brent's form of Pollard's rho method, Massey's
algorithm, Fiduccia's method and the Chinese remainder lift. No upstream code is ported.

Do not read (owner rule, see `AGENTS.md`): Numerical Recipes (any edition, also its code), GSL,
PARI/GP, FLINT, GMP and any other GPL or LGPL code. Their existence may be named; their text and code
may not be read or copied.

Statement: the authors did not read, translate or run the source or tests of any LGPL or GPL library,
of Numerical Recipes, of sympy or of `math-prime-util` while writing this repository, and did not
read or copy OEIS data. Nothing was downloaded.

## Citations

Each row records what the authors read. `none` means that no source text was read, so no page or
equation locator is claimed. The specifications in `spec/` record the same values.

| Source | Locator | Read |
|---|---|---|
| Definitions and recurrences for Fibonacci, Lucas, combinatorial, factorial, figurate, multiplicative, binomial-transform and Moebius-transform functions | `missing` | none |
| Partition generating functions and Euler's pentagonal number theorem; Euler transform definition and recurrence | `missing` | none |
| J. L. Massey (1969), *Shift-register synthesis and BCH decoding*, IEEE Transactions on Information Theory | `missing` | none |
| C. M. Fiduccia (1985), *An efficient formula for linear recurrences*, SIAM Journal on Computing | `missing` | none |
| Miller-Rabin strong probable-prime testing and the deterministic base set for 64-bit integers | `missing` | none |
| The On-Line Encyclopedia of Integer Sequences (OEIS), CC BY-SA 4.0: A-numbers are references named from memory, unverified; no sequence data, formulas, programs or text were read or copied | `missing` | none |
| sympy 1.14.0, BSD-3-Clause: check values only; its source was not read | `route X values only` | none |
| https://raw.githubusercontent.com/ricemath/ricemath-roots/15fc77b485c44db343662499f8178473234f911f/docs/ci-template.md | 2026-12-22 | fd27fba2d1f377fa133f9e04ce338f3efc3375f7e29fa2ee2d6e354e838ae625 | docs/sources/ci-template/ci-template.md |
