SVERIF definitions of done, written from the inputs only, 2026-12-06, base f5e9c44

## Input limits

Read: PLAN.md (scope of release 0.1, cuts, design points C1 to C9, fixture format), AGENTS.md, PROVENANCE.md,
the field lines of all 11 spec files, the `pub use` lines of src/lib.rs, `pub enum Error` of src/error.rs,
the `#define` and prototype lines of capi/include/ricemath_sequences.h, `pub` and function-count lines of
wasm/src/lib.rs, exported `func` lines of go/, the exported names of python/pyrmathsequences/.
Not read: function bodies, tests, fixtures, tools/oracle/. No test was run.
Not available: sympy is not installed on this machine, so the upstream public function list of the
upstream module could not be read. `SKIPPED: sympy 1.14.0 listing of public functions`; the upstream names are
taken from PLAN.md and the spec fields (route X, sympy, is only an oracle for values). No OEIS text is used
(A-numbers are references only). No network was tried. The crate is integer-only: it has no f32 or f64
function, so the float classes of the task text become exact-integer checks (every result is exact or an
error, PLAN.md C9; the tolerance is zero).
Check codes: CMD = a shell command; ORA = a fresh point drawn by SVERIF-2 with the oracle (route O or S; route X
= sympy where installed) at a point not in tests/fixtures/values.tsv; PROP = a property test on fresh points;
READ = read of a public signature or doc line.

## D1 Scope complete

| id | statement | input | check |
|---|---|---|---|
| D1.1 | The 38 functions of the scope list exist as `pub fn` in 11 modules named as in PLAN.md: fibonacci, combinatorial, elementary, partitions, primes, arithmetic, transform, euler_transform, berlekamp_massey, linear_recurrence, guess | PLAN.md scope list | CMD `grep -c 'pub fn' src/<module>.rs` per module and sum the spec `functions:` fields = 38 |
| D1.2 | fibonacci module has fibonacci, lucas, fibonacci_into, fibonacci_index | PLAN.md, spec/fibonacci.yaml functions | READ signatures |
| D1.3 | combinatorial has binomial, catalan, bell, stirling2, stirling1 | PLAN.md, spec/combinatorial.yaml | READ |
| D1.4 | elementary has factorial, double_factorial, subfactorial, polygonal, pyramidal, polygonal_index | PLAN.md, spec/elementary.yaml | READ |
| D1.5 | partitions has partitions_into, distinct_partitions_into | PLAN.md, spec/partitions.yaml | READ |
| D1.6 | primes has is_prime, next_prime, prev_prime, primes_into, nth_prime | PLAN.md, spec/primes.yaml | READ |
| D1.7 | arithmetic has totient, mobius, divisor_count, divisor_sigma, omega, big_omega | PLAN.md, spec/arithmetic.yaml | READ |
| D1.8 | transform has binomial_transform, inverse_binomial_transform, mobius_transform, inverse_mobius_transform | PLAN.md, spec/transform.yaml | READ |
| D1.9 | euler_transform has euler_transform and inverse_euler_transform; berlekamp_massey has berlekamp_massey; linear_recurrence has linear_recurrence_nth and linear_recurrence_nth_mod; guess has guess_linear_recurrence | PLAN.md, spec files | READ |
| D1.10 | Each `pub fn` signature equals the `signatures:` block of its spec file | spec `signatures` | CMD diff of `grep 'pub fn'` of each module against the spec block |
| D1.11 | `pub use` in src/lib.rs exports the 38 functions plus `Error` and `Uint` (the seed functions at the root; the report row added the rest) | PLAN.md C2, src/lib.rs `pub use` | CMD `grep -n 'pub use' src/lib.rs`, compare to the list |
| D1.12 | `Uint` is sealed and implemented for u64 and u128 only; a downstream type cannot implement it | PLAN.md C1 | READ + compile-fail check of an impl in an outside crate |
| D1.13 | The generic functions (fibonacci, lucas, fibonacci_into, binomial, catalan, bell, stirling1/2, factorial family, polygonal, pyramidal, partitions) accept T = u64 and u128 and give the same value where both hold it | PLAN.md C1, spec `types` | ORA: same fresh point for both types |
| D1.14 | Number theory functions take u64; transforms, euler, guess and exact recurrence take i128; BM and nth_mod take u64 | PLAN.md cut 5, spec `types` | READ |
| D1.15 | Excluded by PLAN.md cuts (no function for them): bigint results, holonomic guessing, pi(x), n-th prime at scale, Motzkin, Schroeder, Euler zigzag, Bernoulli numerators, Genocchi | PLAN.md cuts 1, 4, 7 | CMD `grep -rn 'motzkin\|holonomic\|genocchi' src` finds no function; READ |
| D1.16 | Upstream public functions of sympy (ntheory, functions.combinatorial): in scope = those whose names match the 38 (totient, mobius, divisor_count, divisor_sigma, primepi excluded, nextprime, prevprime, isprime, prime, fibonacci, lucas, binomial, catalan, bell, stirling, factorial, subfactorial, ...); every other sympy function is not part of 0.1. The upstream list was not available here (see input limits) | PROVENANCE.md, spec fields | SVERIF-2 lists sympy public names if sympy is installed and names any in neither PLAN.md list nor the scope |
| D1.17 | No `todo!`, `unimplemented!` or stub error remains in src/ | AGENTS.md, PLAN.md status line | CMD `grep -rn 'todo!\|unimplemented!' src/` is empty |
| D1.18 | All 11 spec files say `status: implemented`, none says `planned` | spec status field | CMD `grep -L 'status: implemented' spec/*.yaml` is empty |
| D1.19 | `Error` has exactly InvalidInput { name, reason }, Overflow { reason }, NoValue { reason }, is `#[non_exhaustive]`, has Display and core::error::Error | PLAN.md C3 | READ src/error.rs |
| D1.20 | The crate has no dependency and no dev-dependency, `no_std` with default feature `std`, `publish = false`, no unsafe in the library | PLAN.md owner rules, AGENTS.md 1.5 | CMD `grep -n 'dependencies\|publish\|features' Cargo.toml`; `grep -rn unsafe src/` |
| D1.21 | The crate builds for `thumbv7em-none-eabihf` and has no allocation (no `alloc`, no `Vec`, no `Box` in src/) | PLAN.md "why" 1 | CMD `cargo build --target thumbv7em-none-eabihf`; grep |
| D1.22 | `tools/gate.sh` exits 0 and its last line is GATE GREEN | task text | CMD |

## D2 Formula correct (exact: no tolerance)

| id | statement | input | check |
|---|---|---|---|
| D2.1 | fibonacci(n) and lucas(n) equal F(n), L(n) from the recurrence for 10 fresh n in 0..=186 (u128) | spec/fibonacci.yaml formula | ORA route O, X |
| D2.2 | fibonacci_into(out) of length m gives F(0..m); fibonacci_index(F(n)) = Some(n) for each fresh n; for a non-Fibonacci x it is None; F(1)=F(2)=1 gives the smallest index | spec/fibonacci.yaml, PLAN.md C7 | ORA + PROP (round trip) |
| D2.3 | binomial(n,k) equals C(n,k) at 20 fresh (n,k) pairs, with k > n giving 0 and k > n/2 equal to n-k | spec/combinatorial.yaml | ORA route O and X |
| D2.4 | catalan(n) = C(2n,n)/(n+1); bell(n) the Bell numbers; stirling2 and stirling1 (unsigned) at fresh (n,k) | spec/combinatorial.yaml formula | ORA route O, X |
| D2.5 | stirling1(n,k) and stirling2(n,k) for k = 0 and k > n follow the definition (n = 0, k = 0 gives 1) | spec/combinatorial.yaml | ORA |
| D2.6 | factorial, double_factorial, subfactorial at fresh n (0 included; subfactorial(0) = 1) | spec/elementary.yaml | ORA route O, X |
| D2.7 | polygonal(s,n) is the n-th s-gonal number and pyramidal(s,n) the n-th s-gonal pyramidal number at fresh (s,n) with s >= 3 | spec/elementary.yaml | ORA |
| D2.8 | polygonal_index(s,x) returns Some(n) iff x = polygonal(s,n); None otherwise; checked for fresh member and non-member x | spec/elementary.yaml, PLAN.md C7 | ORA + PROP |
| D2.9 | partitions_into(out) gives p(0..m); distinct_partitions_into gives q(0..m) at fresh prefix lengths | spec/partitions.yaml | ORA route O (coin-change), X |
| D2.10 | is_prime agrees with sympy.isprime at 1000 fresh u64 values drawn near 2^32, 2^53, 2^63, 2^64 and at strong pseudoprimes to base 2 | spec/primes.yaml, PLAN.md C6 | ORA route X and S |
| D2.11 | next_prime(n) is the least prime > n (strict) and prev_prime(n) the greatest prime < n, at fresh n including prime n | spec/primes.yaml | ORA route X |
| D2.12 | primes_into(out) gives the first len(out) primes; nth_prime(n) = primes_into[n-1] for fresh n | spec/primes.yaml | ORA + PROP |
| D2.13 | totient, mobius, divisor_count, divisor_sigma(k,n), omega, big_omega at fresh n up to 2^64-1 (semiprimes of two 32-bit primes, prime powers, primorials) | spec/arithmetic.yaml | ORA route S (factorization), X |
| D2.14 | divisor_sigma(0,n) = divisor_count(n); divisor_sigma(1,n) is the sum of divisors | spec/arithmetic.yaml | ORA + PROP |
| D2.15 | binomial_transform b_n = sum C(n,k) a_k and the inverse, at fresh sequences of length up to 128 | spec/transform.yaml | ORA route O (exact Python ints) |
| D2.16 | mobius_transform and inverse_mobius_transform (Dirichlet-type sum over divisors, 1-based index) at fresh sequences | spec/transform.yaml | ORA route O |
| D2.17 | euler_transform and inverse_euler_transform (index from 1) at fresh sequences; euler_transform of all-ones gives p(n) shifted as the spec says | spec/euler_transform.yaml | ORA route O + D2.9 |
| D2.18 | berlekamp_massey over GF(p) returns the length L and the shortest recurrence for fresh sequences made from a known recurrence with 2L <= len, for fresh primes p below 2^64 | spec/berlekamp_massey.yaml, PLAN.md C8 | ORA route O |
| D2.19 | linear_recurrence_nth equals the direct iteration of the recurrence at fresh n (i128 exact) | spec/linear_recurrence.yaml | ORA route O |
| D2.20 | linear_recurrence_nth_mod(p, n) equals the nth term of the iterated recurrence reduced mod p, at fresh n up to 2^64-1 and p >= 2 (also non-prime p) | spec/linear_recurrence.yaml, PLAN.md C8 | ORA route O with Python pow-matrix |
| D2.21 | guess_linear_recurrence on a fresh sequence made from an integer recurrence of order L and len >= 2L returns Some(L) with the right coefficients | spec/guess.yaml | ORA |
| D2.22 | guess returns None for a sequence with no recurrence of 2L <= len (random terms) | spec/guess.yaml range_note | ORA |
| D2.23 | Each result is exact: no result differs from the oracle by even one unit | PLAN.md C9 | PROP over all D2 points |

## D3 Edges

| id | statement | input | check |
|---|---|---|---|
| D3.1 | fibonacci(93) fits u64 and fibonacci(94) is Overflow for u64; fibonacci(186) fits u128 and fibonacci(187) is Overflow; lucas has its own limits stated in its doc | spec/fibonacci.yaml range_note | ORA at the limits |
| D3.2 | fibonacci_into: empty slice gives Ok(()); a slice of 94 u64 and a slice of 187 u128 are Ok; a slice of 95 u64 and a slice of 188 u128 give Overflow (first Overflow lengths: 95 u64, 188 u128) | PLAN.md C7 | CMD test |
| D3.3 | fibonacci_index accepts every u128 (0, 1, u128::MAX) | spec/fibonacci.yaml range_note | CMD test |
| D3.4 | stirling1 and stirling2 with n > 65535 give InvalidInput n; n = 65535 does not give InvalidInput | spec/combinatorial.yaml | CMD test |
| D3.5 | binomial, catalan, bell, stirling: the first n with a result above the type is Overflow, for u64 and u128 (the last n that fits is the oracle value) | spec/combinatorial.yaml range_note | ORA at the limit found by the oracle |
| D3.6 | binomial has no spurious overflow: every C(n,k) whose value fits the type is returned, for example C(67,33) in u64 and C(130,65) in u128 | PLAN.md C5 | ORA |
| D3.7 | polygonal, pyramidal with s < 3 give InvalidInput s; s = 3 does not | spec/elementary.yaml | CMD test |
| D3.8 | polygonal_index with s < 3 gives InvalidInput s; x = 0 and x = u64::MAX are handled | spec/elementary.yaml | CMD test |
| D3.9 | factorial, double_factorial, subfactorial: largest n that fits u64 and u128 gives a value, n + 1 gives Overflow | spec/elementary.yaml | ORA at the limit |
| D3.10 | partitions_into: len 417 (n = 416 last index) fits u64 and index 417 is Overflow; for u128 the limit is 1458; distinct_partitions_into limits 791 (u64) and 2821 (u128); length 0 is Ok | spec/partitions.yaml range_note | ORA at the limits |
| D3.11 | is_prime(0), is_prime(1) are false; is_prime(2) true; is_prime(u64::MAX) false; is_prime of the largest u64 prime true | spec/primes.yaml | ORA |
| D3.12 | next_prime(largest u64 prime) and next_prime(u64::MAX) give Overflow; next_prime(0) = 2 | spec/primes.yaml range_note | CMD test |
| D3.13 | prev_prime(n) for n <= 2 gives NoValue (n = 0, 1, 2); prev_prime(3) = 2 | spec/primes.yaml range_note | CMD test |
| D3.14 | nth_prime(0) gives InvalidInput n; nth_prime(1) = 2 | spec/primes.yaml range_note | CMD test |
| D3.15 | primes_into with an empty slice does nothing; a long slice (10^5 terms) ends with the oracle prime | spec/primes.yaml | ORA |
| D3.16 | totient, mobius, divisor_count, divisor_sigma, omega, big_omega with n = 0 give InvalidInput n; n = 1 gives 1, 1, 1, 1, 0, 0 | spec/arithmetic.yaml range_note | CMD test |
| D3.17 | arithmetic functions at n = u64::MAX and at the largest prime and the largest prime square below 2^64 give the oracle value (factorization worst cases) | spec/arithmetic.yaml, PLAN.md C6 | ORA |
| D3.18 | divisor_sigma with k and n whose sum does not fit u64 gives Overflow; the same sum that fits is returned | spec/arithmetic.yaml range_note | ORA |
| D3.19 | transforms: input longer than 128 terms for binomial_transform and inverse gives InvalidInput a; 128 terms is accepted | spec/transform.yaml range_note, PLAN.md cut 6 | CMD test |
| D3.20 | transforms: out shorter than the input gives InvalidInput out; empty input gives Ok | spec/transform.yaml range_note | CMD test |
| D3.21 | transforms and euler: a case where an intermediate value overflows i128 but the exact result would fit is Overflow by the stated rule (the doc names the order of the checks) | PLAN.md C5 | READ doc + ORA row |
| D3.22 | euler_transform and inverse_euler_transform: out or work shorter than the input give InvalidInput out or work; empty input gives Ok | spec/euler_transform.yaml range_note | CMD test |
| D3.23 | berlekamp_massey: p not prime gives InvalidInput p; an element >= p gives InvalidInput seq; out shorter than len gives InvalidInput out; work shorter than 2 len + 2 gives InvalidInput work | spec/berlekamp_massey.yaml range_note | CMD test |
| D3.24 | berlekamp_massey with p = 2, p = 3 and the largest prime below 2^64 give the oracle result (products through u128) | PLAN.md C8 | ORA |
| D3.25 | berlekamp_massey of the zero sequence and of a one-term sequence gives L = 0 or 1 as the oracle says | spec/berlekamp_massey.yaml | ORA |
| D3.26 | linear_recurrence_nth with empty coeffs or init of a different length gives InvalidInput; work shorter than L gives InvalidInput work | spec/linear_recurrence.yaml range_note | CMD test |
| D3.27 | linear_recurrence_nth_mod with p < 2 gives InvalidInput p; work shorter than 4 L gives InvalidInput work; n = 0 and n < L return init[n] mod p | spec/linear_recurrence.yaml | CMD test |
| D3.28 | linear_recurrence_nth with a growth that leaves i128 gives Overflow (for example the doubling recurrence at n = 127 and 128) | spec/linear_recurrence.yaml, PLAN.md C5 | ORA at the limit |
| D3.29 | guess_linear_recurrence: out shorter than len gives InvalidInput out; work shorter than 5 len + 2 gives InvalidInput work; a sequence with len < 2 L gives None, not a wrong answer | spec/guess.yaml range_note, PLAN.md C8 | CMD test + ORA |
| D3.30 | guess_linear_recurrence with terms near i128::MAX gives Overflow by the stated rule and never a wrong Some | PLAN.md C5, spec/guess.yaml | CMD test |
| D3.31 | Each variant of Error is reachable from a public call: InvalidInput (D3.4), Overflow (D3.1), NoValue (D3.13) | PLAN.md C3 | CMD test per variant |
| D3.32 | A function with several invalid arguments reports the first one in the order the doc gives (InvalidInput is checked first, before Overflow) | PLAN.md C3 | CMD test |
| D3.33 | The Overflow case never writes a wrong value as Ok; after Overflow the slice content is not relied on | PLAN.md C7 | READ docs |

## D4 Properties

| id | statement | input | check |
|---|---|---|---|
| D4.1 | F(n+2) = F(n+1) + F(n); L(n) = F(n-1) + F(n+1); F(2n) = F(n) L(n) | formula identities | PROP on fresh n |
| D4.2 | Pascal rule C(n,k) = C(n-1,k-1) + C(n-1,k); symmetry C(n,k) = C(n,n-k); row sum 2^n | field | PROP |
| D4.3 | Catalan(n) = C(2n,n) - C(2n,n+1); Bell recurrence B(n+1) = sum C(n,k) B(k) | field | PROP |
| D4.4 | stirling2 row sum is Bell(n); stirling1 (unsigned) row sum is n! | field | PROP |
| D4.5 | stirling2(n,k) = k stirling2(n-1,k) + stirling2(n-1,k-1); stirling1 satisfies c(n,k) = (n-1) c(n-1,k) + c(n-1,k-1) | field | PROP |
| D4.6 | n! = n (n-1)!; double_factorial(n) = n double_factorial(n-2); subfactorial(n) = n subfactorial(n-1) + (-1)^n; sum over k of C(n,k) subfactorial(k) = n! | field | PROP |
| D4.7 | polygonal(3,n) is triangular, polygonal(4,n) = n^2; polygonal(s,n+1) - polygonal(s,n) = (s-2) n + 1 | field | PROP |
| D4.8 | Round trip: polygonal_index(s, polygonal(s,n)) = Some(n); fibonacci_index(fibonacci(n)) = Some(n) for n >= 3 and for n = 0; fibonacci_index follows the smallest-index rule, so F(1) = F(2) = 1 gives fibonacci_index(1) = Some(1) (index(1) = Some(1)) | PLAN.md C7 | PROP |
| D4.9 | Euler pentagonal recurrence for p(n); p is nondecreasing; q(n) <= p(n); q equals the number of partitions into odd parts (product identity) | field | PROP |
| D4.10 | primes_into is strictly increasing; the n-th prime is greater than n; next_prime(prev_prime(n)) >= n; prev_prime(next_prime(n)) <= n; no prime strictly between next_prime(n) and n | field | PROP |
| D4.11 | totient(m n) = totient(m) totient(n) and mobius, divisor_count, divisor_sigma multiplicative for coprime m and n; omega additive, big_omega completely additive | field | PROP |
| D4.12 | sum over d | n of totient(d) = n; sum over d | n of mobius(d) = [n = 1]; totient(p) = p - 1 for a prime p | field | PROP |
| D4.13 | mobius is 0 iff n has a square factor; mobius(n) = (-1)^omega(n) when squarefree; omega(n) <= big_omega(n) | field | PROP |
| D4.14 | Round trip: inverse_binomial_transform(binomial_transform(a)) = a, and the other order, for lengths up to 128 | field | PROP |
| D4.15 | binomial transform of the all-ones sequence is 2^n; binomial transform of the constant sequence c is c 2^n | field | PROP |
| D4.16 | Round trip: inverse_mobius_transform(mobius_transform(a)) = a, and the other order | field | PROP |
| D4.17 | Round trip: inverse_euler_transform(euler_transform(a)) = a, and the other order | field | PROP |
| D4.18 | Linearity: the four transforms of x a + y b equal x T(a) + y T(b) when no overflow occurs | field | PROP |
| D4.19 | berlekamp_massey: the returned recurrence regenerates the whole input sequence mod p; L <= len / 2 for the sequences with 2L <= len; L is minimal against the oracle | PLAN.md C8 | PROP |
| D4.20 | Consistency: linear_recurrence_nth_mod(c, init, n, p) equals linear_recurrence_nth(...) mod p when the exact value does not overflow | PLAN.md C8 | PROP |
| D4.21 | Consistency: linear_recurrence_nth with the Fibonacci coefficients equals fibonacci(n); with the Lucas init equals lucas(n) | field | PROP |
| D4.22 | Round trip: guess_linear_recurrence of the first len terms of linear_recurrence_nth(...) returns the generating recurrence (or a shorter one that also holds) and the guessed recurrence reproduces all given terms | PLAN.md C8 | PROP |
| D4.23 | Monotonic growth: F(n), p(n), the prime sequence and n! are non-decreasing in n over the whole range that fits | field | PROP |
| D4.24 | Equal results for u64 and u128 wherever the u64 result fits (type independence) | PLAN.md C1 | PROP |
| D4.25 | Purity: calling a function twice with the same arguments gives the same result (no hidden state, no allocation) | PLAN.md C4 | PROP |

## D5 Bindings agree

Surfaces present on the base: C (capi/, 38 functions + `rm_sequences_error_kind`, `rm_sequences_error_kind_name`, `rm_sequences_version`),
wasm (wasm/, `rm_sequences_wasm_function_count` = 38), Go pure (go/, 38 exported functions),
Python ctypes (python/pyrmathsequences/). A binding that is absent from the base is not a finding.

| id | statement | input | check |
|---|---|---|---|
| D5.1 | C header declares one `rm_sequences_<name>` for each of the 38 functions: totient, mobius, divisor_count, divisor_sigma, omega, big_omega, binomial, catalan, bell, stirling2, stirling1, berlekamp_massey, factorial, double_factorial, subfactorial, polygonal, pyramidal, polygonal_index, euler_transform, inverse_euler_transform, fibonacci, lucas, fibonacci_into, fibonacci_index, guess_linear_recurrence, linear_recurrence_nth, linear_recurrence_nth_mod, partitions_into, distinct_partitions_into, primes_into, is_prime, next_prime, prev_prime, nth_prime, binomial_transform, inverse_binomial_transform, mobius_transform, inverse_mobius_transform | capi/include/ricemath_sequences.h | CMD `grep -c '^int32_t rm_sequences_' header` = 38 + names compared to D1.2 to D1.9 |
| D5.2 | C status codes map the Rust variants: OK 0, INVALID_INPUT 1 = InvalidInput, OVERFLOW 2 = Overflow, NO_VALUE 3 = NoValue, plus NULL_POINTER 4, PANIC 5, UNKNOWN_ERROR 6; `rm_sequences_error_kind_name` gives a name for each code | header `#define` | CMD C test for each code |
| D5.3 | C functions return NULL_POINTER (not a crash) for a null pointer argument; no panic crosses the boundary (PANIC code) | header, D5.2 | CMD C test |
| D5.4 | C error detail (EXPECTED, FOUND, INDEX flags) is filled for InvalidInput and Overflow where the doc says so | header `DETAIL_*` | CMD C test |
| D5.5 | C widths are right: u128 and i128 pass as `rm_sequences_u128` / `rm_sequences_i128`, which the header defines as typedefs of the native `__int128` types, and round-trip at 0, 1, 2^64, 2^127 - 1, -2^127 | header types | CMD C test |
| D5.6 | C replay of the fixtures gives the Rust result, exact | PLAN.md fixture format | CMD `cargo test -p` capi + C test |
| D5.7 | C results at fresh oracle points equal the oracle (types u64 for the generic functions: u128 results above u64 give Overflow, as the header says) | D2 points | ORA through C |
| D5.8 | wasm exposes 38 functions (`rm_sequences_wasm_function_count` = 38) with a name for each (`rm_sequences_wasm_function_name`), and the names equal the Rust names | wasm/src/lib.rs | CMD node script over wasm/js |
| D5.9 | wasm status values map InvalidInput, Overflow, NoValue and the panic and null cases, with `rm_sequences_wasm_status_name` for each | wasm/src/lib.rs | CMD node script |
| D5.10 | wasm number passing: u64, u128 and i128 arguments above 2^53 are passed without loss (not as a plain double), and the `.d.ts` file lists the 38 names | wasm/js/sequences.d.ts | CMD node script + READ |
| D5.11 | wasm replay of the fixtures and fresh oracle points equals the Rust result | fixture rule | CMD node + ORA |
| D5.12 | Go pure exports 38 functions: Totient, Mobius, DivisorCount, DivisorSigma, Omega, BigOmega, BerlekampMassey, Binomial, Catalan, Bell, Stirling2, Stirling1, Factorial, DoubleFactorial, Subfactorial, Polygonal, Pyramidal, PolygonalIndex, EulerTransform, InverseEulerTransform, Fibonacci, Lucas, FibonacciInto, FibonacciIndex, GuessLinearRecurrence, LinearRecurrenceNth, LinearRecurrenceNthMod, PartitionsInto, DistinctPartitionsInto, IsPrime, NextPrime, PrevPrime, PrimesInto, NthPrime, BinomialTransform, InverseBinomialTransform, MobiusTransform, InverseMobiusTransform | go/*.go | CMD `grep -n '^func [A-Z]' go/*.go` (non-test) = 38 |
| D5.13 | Go errors: ErrInvalidInput, ErrOverflow, ErrNoValue exist; the typed errors satisfy `errors.Is` for their sentinel; each Rust variant maps to exactly one | go/errors.go | CMD `go test` + READ |
| D5.14 | Go has no cgo and no dependency (pure) and builds on its own | task text "Go pure" | CMD `go build ./...`, `grep -n import go/*.go` |
| D5.15 | Go replay of the fixtures and fresh oracle points equals the Rust result; the Go limits (Overflow points) are equal to the Rust limits | fixture rule | CMD `go test ./...` + ORA |
| D5.16 | Python ctypes exports the 38 function names in `__init__.py` and `__init__.pyi` | python/pyrmathsequences/ | CMD python `-I` import and compare `__all__` to the 38 names |
| D5.17 | Python errors: code 1 gives `InvalidInputError` (a ValueError), 2 gives `SequencesOverflowError`, 3 gives `NoValueError`, the others a base `SequencesError`; no code is left unmapped | python/pyrmathsequences/_errors.py | CMD python script over every code |
| D5.18 | Python ints of any size map to u64, u128 and i128 without loss; an out-of-range Python int raises an error, not a wrap | _functions.py `_encode` | CMD python script |
| D5.19 | Python replay of the fixtures and fresh oracle points equals the Rust result (this check uses a script, not a test of the project) | fixture rule | CMD + ORA |
| D5.20 | All four surfaces return the same Overflow boundary for D3.1, D3.5, D3.9, D3.10 | D3 | ORA through each surface |
| D5.21 | The calling rules are the same on each surface: argument order and names equal the spec signature (the Rust order) | spec signatures | READ |
| D5.22 | The pyo3 module, SIMD and other chains that are open in the task service are not checked | task text | none (not a finding) |

## D6 Docs

| id | statement | input | check |
|---|---|---|---|
| D6.1 | Every `pub` item (38 functions, `Error`, `Uint`, each module) has a doc comment | AGENTS.md lint standard | CMD `cargo doc` with `missing_docs` deny; `grep 'missing_docs' src/lib.rs` |
| D6.2 | Each function doc states the units or domain (type of each argument), the valid range, and the errors in the order they are checked | spec range_note, PLAN.md C3 | READ docs for 38 functions |
| D6.3 | Each function doc names its method and a citation (or says no source text was read), matching the spec `citations` field | spec citations, PROVENANCE.md | READ |
| D6.4 | Each function doc has a compiling example (doctest) | task text D6 | CMD `cargo test --doc` and count of examples >= 38 |
| D6.5 | Each doc states the number-type rule: this crate has no float function, so the f32/f64 rule of D45 reads "not applicable; exact integer"; the docs of generic functions say they use `T: Uint` | owner decision D45, PLAN.md C1 | READ |
| D6.6 | No citation locator is invented: each spec citation with `read: none` has `locator: missing` or a descriptive locator that names a route and no page, section or line (descriptive-locator exception, for example `locator: "route X values only"` with `read: none`); a page number, section or line with `read: none` fails | CLAUDE.md citation rule | CMD `grep -n 'locator' spec/*.yaml` |
| D6.7 | A-numbers in docs are named as references only; no OEIS data or text is in the repository | AGENTS.md 1.3 | CMD grep of A-number lines and READ of 10 sampled doc comments |
| D6.8 | PROVENANCE.md lists every source the specs cite (sympy, standard library, OEIS, Massey 1969, Fiduccia 1985, math-prime-util) | PROVENANCE.md | READ |
| D6.9 | Docs and sources name no build machine, no development branch and no absolute path | AGENTS.md 1.6, task text | CMD grep for an absolute path prefix and for branch names |
| D6.10 | docs/c-api.md, wasm.md, go.md, python.md list the same 38 functions as the code; an outdated PLAN.md sentence on later bindings is at most a doc finding | docs/ files, owner decision | CMD grep of names; READ |

## D7 Tests mean what they say

| id | statement | input | check |
|---|---|---|---|
| D7.1 | Fixture values come from `tools/oracle/gen_fixtures.py` and formulas.py, never from the crate; the oracle has no call of the crate | AGENTS.md 2.1, 2.4 | CMD `grep -rn ricemath tools/oracle/` finds no crate call |
| D7.2 | `tools/check_fixtures.py` passes: MANIFEST hashes equal the files; there is only the file values.tsv | AGENTS.md 2.3 | CMD `python3 -I tools/check_fixtures.py` |
| D7.3 | Fixture header names the generator, its version, and the Python and sympy versions | PLAN.md fixture format | READ first lines of values.tsv |
| D7.4 | No test uses a tolerance (every comparison is `assert_eq`): no `abs`, `eps`, `approx` in tests | PLAN.md C9 | CMD `grep -rn 'eps\|approx\|tolerance' tests/` |
| D7.5 | No test is `#[ignore]` without a reason string; no `#[allow]` (only `#[expect]` with a reason) | CLAUDE.md lint rule | CMD `grep -rn '#\[ignore\|#\[allow' src tests capi wasm` |
| D7.6 | Every fixture row has `o` and `x` (route O and route X) or says why not; rows with `error = Overflow` have the C5 reason | PLAN.md fixture format | READ + CMD awk over columns |
| D7.7 | The fixture holds, for each of the 38 functions, at least one ordinary row and one edge row, and one error row for each fallible function; infallible-function exception: `is_prime` and `primes_into` return no error, so they need no error row | PLAN.md fixture format | CMD awk count per function |
| D7.8 | The fixture holds a row where the C5 rule gives Overflow but the exact value would fit | PLAN.md C5 | CMD grep rows with `Overflow` for transforms, guess, exact recurrence |
| D7.9 | Mutation: the mutants at the bar are all caught; SVERIF-2 draws five fresh points and a mutated copy fails for each | done bar | CMD `cargo mutants` result file or sample |
| D7.10 | Test names say what they check; each test of a function is in the test file of its module | AGENTS.md, one-file-set rule | READ test names with `cargo test -- --list` |
| D7.11 | The unit tests of private helpers (`gcd`, `isqrt`, `mul_mod`, `pow_mod`, `checked_mul_div`, `is_prime`, `factor`) check against exact values from the oracle | PLAN.md C6 | READ |
| D7.12 | The doc examples run in the gate (`tests/doc_examples.rs`) and each has an assertion | task text D6 | CMD `cargo test --test doc_examples` |
