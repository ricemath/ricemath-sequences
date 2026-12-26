# Methods of src/arithmetic.rs

Every function takes n >= 1 (n = 0 gives `InvalidInput` for `n`). Each one first splits n into
prime powers p^e with the shared factoring routine (the same split for all six functions), then
combines the pairs (p, e) as below. For n = 1 the split is empty.

## totient

Calculates phi(n), the count of integers in 1..=n coprime to n.

Equation: phi(n) = product over p^e || n of p^(e-1) (p - 1).

Steps: start at 1; for each pair (p, e) multiply by p^(e-1) * (p - 1). No overflow check is needed:
each factor and each partial product is at most n. Range: 1 <= n <= u64::MAX; error: n = 0.

Derivation: phi(n) counts the residues mod n that are coprime to n. By the Chinese remainder
theorem the residues mod n correspond one to one to the tuples of residues mod each p^e, and a
residue is coprime to n exactly when each component is coprime to its p. Modulo p^e, the residues
not coprime to p are the multiples of p, which are p^(e-1) in number, so p^e - p^(e-1) =
p^(e-1) (p - 1) residues are coprime. The count for n is the product of these counts.

## mobius

Calculates mu(n): 0 when a prime squared divides n, else (-1)^r with r the number of distinct primes.

Definition: mu(n) = 0 if some exponent e > 1; mu(n) = (-1)^r if n is square-free with r prime factors;
mu(1) = 1.

Steps: start at 1; for each pair (p, e): if e > 1 return 0 at once; else negate the result.
Range: 1 <= n <= u64::MAX; error: n = 0. The definition is the source.

## divisor_count

Calculates d(n), the number of divisors of n.

Equation: d(n) = product of (e + 1).

Steps: start at 1; multiply by e + 1 for each pair. Range: 1 <= n <= u64::MAX; error: n = 0.

Derivation: by unique factorization each divisor of n is a product of p^i with 0 <= i <= e for each
prime power p^e of n, and different choices of exponents give different divisors. The choices for
each prime are independent, and a prime has e + 1 choices, so the count is the product of the e + 1.

## divisor_sigma

Calculates sigma_k(n), the sum of the k-th powers of the divisors of n (k = 0 gives d(n)).

Equation: sigma_k(n) = product of (1 + p^k + p^(2k) + ... + p^(e k)).

Steps (in u128): for each pair (p, e) compute power = p^k with a checked power; then run e times:
term = term * power, sum = sum + term (both checked), starting from term = sum = 1; multiply the
result by sum (checked). The result is converted to the output type T. Any failed check, or a result
that does not fit T, is `Error::Overflow`. Error: n = 0 is `InvalidInput`.

Derivation: by unique factorization the divisors of n are the products of one factor p^i (0 <= i <= e)
for each prime power, each divisor once. The k-th power of the product is the product of the k-th
powers, so the sum over the divisors expands into the product, over the primes, of the sums of
p^(i k) for i = 0..=e. Each such sum is the loop above.

## omega

Calculates the number of distinct prime factors of n. Definition: omega(n) = r for n = product of r
prime powers. Steps: count the pairs of the split that have e != 0. omega(1) = 0. Error: n = 0.

## big_omega

Calculates the number of prime factors of n with multiplicity. Definition: Omega(n) = sum of the
exponents e. Steps: sum the e of the split. Omega(1) = 0. Error: n = 0.
