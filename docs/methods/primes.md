# Methods of src/primes.rs

## is_prime

Calculates whether n is prime, exactly for each u64. Steps the code does: n < 2 is false; trial
division by the small primes 2 to 47 (n equal to one is true; a multiple is false); n below
49 * 49 = 2401 is true; otherwise n is prime when it is a strong probable prime to each of the first
12 prime bases 2 to 37 (Miller-Rabin rounds with 128-bit modular products).
The deterministic claim for all u64 with these 12 bases rests on a published result that nobody read
here; the tests check boundary cases only. No source was read: gap list.

## next_prime

Calculates the smallest prime above n. Steps: add 1 (a u64 overflow is `Error::Overflow`); test with
`is_prime`; repeat. The definition of the helper.

## prev_prime

Calculates the largest prime below n. n <= 2 gives `Error::NoValue`. Steps: subtract 1 and test with
`is_prime` until one is prime. The definition of the helper.

## primes_into

Fills `out` with the first primes 2, 3, 5, .... Steps: 2, then an odd-only segmented sieve of
Eratosthenes: segments of 16384 odd candidates; striking multiples from p^2 for each odd p up to the
square root of the segment end, p taken from a base sieve of 4096 odd flags when p is small enough and
from `is_prime` otherwise. Entries beyond the number of primes below 2^64 are left unchanged (not reached).
No source was read: gap list.

## nth_prime

Calculates the n-th prime (1-based). n = 0 is InvalidInput. Steps: walk the prime sequence of
primes_into and return the n-th. A walk that ends first is Overflow. The definition of the helper.

## prime_count_work_len

Calculates the `work` length that `prime_count` needs: 2 (isqrt(x) + 1), saturating at `usize::MAX`.
The definition of the helper.

## prime_count

Calculates pi(x), the number of primes <= x. x < 2 gives 0; `work.len() >= 2 (isqrt(x) + 1)` else
InvalidInput. Steps: with r = isqrt(x), two tables: lo[v] = count of integers in 2..=v and hi[i] = the
count in 2..=floor(x/i). For each p from 2 to r that is still a prime in lo: subtract from hi[i] (i up
to min(r, x / p^2)) and lo[v] (v from r down to p^2) the entries of the numbers that p removes, using
hi[i p] or lo[floor(x / (i p))]. The answer is hi[1]. This is the sieve on the values floor(x/i). No
source was read: gap list.
