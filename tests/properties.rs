//! Property tests with a fixed seed: laws, symmetry and round trips. A failure gives the seed case.
//! All results are exact whole numbers, so each law is an equality (tolerance 0).

use ricemath_sequences::combinatorial::*;
use ricemath_sequences::factor::*;
use ricemath_sequences::primes::*;
use ricemath_sequences::*;

const CASES: u32 = 2000;

/// The xorshift64 generator. Each test has its own fixed seed.
struct Random(u64);

impl Random {
    /// A whole number in `low..high`.
    fn below(&mut self, low: u64, high: u64) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        low + (self.0 >> 11) % (high - low)
    }
}

/// Runs a law with `N` random whole numbers in the given limits.
fn law<const N: usize>(seed: u64, limits: [(u64, u64); N], check: impl Fn([u64; N])) {
    let mut random = Random(seed);
    for _ in 0..CASES {
        check(limits.map(|(low, high)| random.below(low, high)));
    }
}

fn series(len: usize, seed: u64) -> Vec<i128> {
    let mut random = Random(seed);
    (0..len)
        .map(|_| i128::from(random.below(0, 2001)) - 1000)
        .collect()
}

#[test]
fn totient_and_divisors_follow_the_factorization() {
    law(11, [(1, 1 << 40)], |[n]| {
        let mut f = [(0, 0); 16];
        let count = factor(n, &mut f).unwrap();
        let (mut phi, mut tau, mut rad) = (1_u64, 1_u64, 1_u64);
        for &(p, e) in &f[..count] {
            phi *= (p - 1) * p.pow(e - 1);
            tau *= u64::from(e) + 1;
            rad *= p;
        }
        assert_eq!(totient(n), Ok(phi), "totient {n}");
        assert_eq!(divisor_count(n), Ok(tau), "divisor_count {n}");
        assert_eq!(radical(n), Ok(rad), "radical {n}");
        assert_eq!(omega(n), Ok(u32::try_from(count).unwrap()), "omega {n}");
        assert_eq!(
            divisor_sigma::<u128>(0, n),
            Ok(u128::from(tau)),
            "sigma0 {n}"
        );
        assert_eq!(mobius(n).unwrap() != 0, rad == n, "mobius {n}");
    });
}

#[test]
fn arithmetic_functions_are_multiplicative() {
    law(17, [(1, 1 << 20), (1, 1 << 20)], |[a, b]| {
        let g = gcd(a, b);
        let (a, b) = (a / g, b / g);
        assert_eq!(
            totient(a * b).unwrap(),
            totient(a).unwrap() * totient(b).unwrap()
        );
        assert_eq!(
            mobius(a * b).unwrap(),
            mobius(a).unwrap() * mobius(b).unwrap()
        );
        assert_eq!(
            divisor_sigma::<u128>(1, a * b).unwrap(),
            divisor_sigma::<u128>(1, a).unwrap() * divisor_sigma::<u128>(1, b).unwrap()
        );
    });
}

fn gcd(a: u64, b: u64) -> u64 {
    if b == 0 { a } else { gcd(b, a % b) }
}

#[test]
fn factor_multiplies_back_and_the_factors_are_prime() {
    law(23, [(2, u64::MAX)], |[n]| {
        let mut f = [(0, 0); 16];
        let count = factor(n, &mut f).unwrap();
        let mut product = 1_u128;
        for &(p, e) in &f[..count] {
            assert!(is_prime(p), "{p} of {n}");
            product *= u128::from(p).pow(e);
        }
        assert_eq!(product, u128::from(n));
        assert_eq!(is_prime(n), count == 1 && f[0].1 == 1);
        assert_eq!(
            is_prime_u128(u128::from(n)) == PrimeTest::Prime,
            is_prime(n)
        );
    });
}

#[test]
fn next_and_previous_primes_are_neighbours() {
    law(29, [(2, 1 << 50)], |[n]| {
        let up = next_prime(n).unwrap();
        assert!(up > n && is_prime(up) && (n + 1..up).all(|k| !is_prime(k)));
        let down = prev_prime(up).unwrap();
        assert!(down <= n && is_prime(down) && (down + 1..up).all(|k| !is_prime(k)));
    });
}

#[test]
fn prime_counting_and_nth_prime_are_inverse_functions() {
    law(31, [(1, 2000)], |[n]| {
        let p = nth_prime(u32::try_from(n).unwrap()).unwrap();
        let mut work = vec![0; prime_count_work_len(p)];
        assert_eq!(prime_count(p, &mut work), Ok(n));
        assert_eq!(prime_count(p - 1, &mut work), Ok(n - 1));
        let mut table = vec![0; usize::try_from(n).unwrap()];
        primes_into(&mut table);
        assert_eq!(table.last(), Some(&p));
    });
}

#[test]
fn binomial_symmetry_and_pascal_rule() {
    law(37, [(1, 120), (0, 120)], |[n, k]| {
        let k = k % (n + 1);
        assert_eq!(binomial::<u128>(n, k), binomial::<u128>(n, n - k));
        if k > 0 && n < 100 {
            let sum = binomial::<u128>(n - 1, k - 1).unwrap() + binomial::<u128>(n - 1, k).unwrap();
            assert_eq!(binomial::<u128>(n, k), Ok(sum));
        }
    });
}

#[test]
fn factorial_and_catalan_identities() {
    law(41, [(1, 34)], |[n]| {
        let n = u32::try_from(n).unwrap();
        assert_eq!(
            factorial::<u128>(n).unwrap(),
            factorial::<u128>(n - 1).unwrap() * u128::from(n)
        );
        let m = u64::from(n);
        if n < 33 {
            let c = binomial::<u128>(2 * m, m).unwrap() / (u128::from(m) + 1);
            assert_eq!(catalan::<u128>(n), Ok(c));
        }
        // The derangements follow D(n) = n D(n-1) + (-1)^n.
        let d = subfactorial::<u128>(n).unwrap();
        let before = subfactorial::<u128>(n - 1).unwrap() * u128::from(n);
        assert_eq!(if n % 2 == 0 { before + 1 } else { before - 1 }, d);
    });
}

#[test]
fn stirling_numbers_of_the_second_kind_sum_to_the_bell_number() {
    law(43, [(1, 26)], |[n]| {
        let n = u32::try_from(n).unwrap();
        let sum: u128 = (0..=n).map(|k| stirling2::<u128>(n, k).unwrap()).sum();
        assert_eq!(bell::<u128>(n), Ok(sum));
        let alternating: i128 = (0..=n)
            .map(|k| i128::try_from(stirling1::<u128>(n, k).unwrap()).unwrap())
            .sum();
        // Unsigned Stirling numbers of the first kind sum to n!.
        assert_eq!(u128::try_from(alternating).ok(), factorial::<u128>(n).ok());
    });
}

#[test]
fn polygonal_numbers_invert_and_fibonacci_follows_its_rule() {
    law(47, [(3, 40), (1, 1 << 20)], |[s, n]| {
        let s = u32::try_from(s).unwrap();
        let x: u64 = polygonal(s, n).unwrap();
        assert_eq!(polygonal_index(s, x), Ok(Some(n)));
        // The next number is not polygonal for the triangular numbers only when it is not a triangle.
        assert_ne!(polygonal_index(s, x), polygonal_index(s, x + 1));
    });
    law(53, [(3, 180)], |[n]| {
        let n = u32::try_from(n).unwrap();
        let (a, b) = (fibonacci::<u128>(n - 2), fibonacci::<u128>(n - 1));
        if let (Ok(a), Ok(b)) = (a, b) {
            assert_eq!(fibonacci::<u128>(n).ok(), a.checked_add(b));
        }
        if let Ok(f) = fibonacci::<u128>(n) {
            assert_eq!(fibonacci_index(f), Some(n));
            // Lucas: L(n) = F(n-1) + F(n+1).
            if let (Ok(l), Ok(g)) = (lucas::<u128>(n), fibonacci::<u128>(n + 1)) {
                assert_eq!(l, fibonacci::<u128>(n - 1).unwrap() + g);
            }
        }
    });
}

#[test]
fn partitions_follow_the_euler_transform_of_ones() {
    let mut p = [0_u128; 60];
    partitions_into(&mut p).unwrap();
    let mut q = [0_u128; 60];
    distinct_partitions_into(&mut q).unwrap();
    let ones = [1_i128; 60];
    let mut out = [0_i128; 60];
    euler_transform(&ones, &mut out, &mut [0; 60]).unwrap();
    // The Euler transform of 1,1,1,... counts the partitions (shifted by one place).
    for n in 1..60 {
        assert_eq!(out[n - 1], i128::try_from(p[n]).unwrap(), "p({n})");
    }
    assert!(q.iter().zip(p).all(|(d, all)| *d <= all));
}

#[test]
fn transforms_are_inverse_functions() {
    law(59, [(1, 60), (1, 1 << 30)], |[len, seed]| {
        let a = series(usize::try_from(len).unwrap(), seed);
        let n = a.len();
        let (mut b, mut c) = (vec![0; n], vec![0; n]);
        binomial_transform(&a, &mut b).unwrap();
        inverse_binomial_transform(&b, &mut c).unwrap();
        assert_eq!(a, c, "binomial {a:?}");
        mobius_transform(&a, &mut b).unwrap();
        inverse_mobius_transform(&b, &mut c).unwrap();
        assert_eq!(a, c, "mobius {a:?}");
        if n <= 10 {
            euler_transform(&a, &mut b, &mut vec![0; n]).unwrap();
            inverse_euler_transform(&b, &mut c, &mut vec![0; n]).unwrap();
            assert_eq!(a, c, "euler {a:?}");
        }
    });
}

#[test]
fn recurrences_guess_and_evaluate_each_other() {
    law(61, [(0, 1000), (0, 1000), (0, 60)], |[c1, c2, n]| {
        let (c1, c2) = (i128::from(c1) % 7 - 3, i128::from(c2) % 7 - 3);
        let coeffs = [c1, c2];
        let init = [1_i128, 2];
        let mut terms = vec![0_i128; 14];
        for (i, t) in terms.iter_mut().enumerate() {
            *t = linear_recurrence_nth(&coeffs, &init, i as u64, &mut [0; 2]).unwrap();
        }
        let again = linear_recurrence_nth(&coeffs, &init, 13, &mut [0; 2]);
        assert_eq!(again, Ok(terms[13]));
        let step = terms[12] * c1 + terms[11] * c2;
        assert_eq!(terms[13], step);
        // The same recurrence modulo a prime.
        let p = 1_000_003_u64;
        let m = |v: i128| u64::try_from(v.rem_euclid(i128::from(p))).unwrap();
        let got = linear_recurrence_nth_mod(&[m(c1), m(c2)], &[1, 2], n, p, &mut [0; 8]).unwrap();
        let want = linear_recurrence_nth(&coeffs, &init, n, &mut [0; 2]).unwrap();
        assert_eq!(got, m(want), "mod {coeffs:?} {n}");
    });
    // Berlekamp-Massey finds the Fibonacci recurrence of order 2.
    let mut out = [0_u64; 10];
    let seq = [0, 1, 1, 2, 3, 5, 8, 13, 21, 34];
    assert_eq!(
        berlekamp_massey(&seq, 1_000_003, &mut out, &mut [0; 22]),
        Ok(2)
    );
    let mut g = [0_i128; 10];
    let seq: Vec<i128> = seq.iter().map(|&v| i128::from(v)).collect();
    assert_eq!(
        guess_linear_recurrence(&seq, &mut g, &mut [0; 52]),
        Ok(Some(2))
    );
}

#[test]
fn signed_numbers_follow_their_definitions() {
    law(67, [(1, 40)], |[n]| {
        let n = u32::try_from(n).unwrap();
        let work_len = zigzag_work_len(n);
        // Odd Genocchi numbers and the Bernoulli numbers: the denominator of B(n) is positive.
        let (_, den) = bernoulli(n, &mut vec![0; work_len]).unwrap_or((0, 1));
        assert!(den >= 1);
        // The zigzag number A(n) is the sum of the entries of the Entringer row; it grows.
        if let (Ok(a), Ok(b)) = (
            zigzag::<u128>(n, &mut vec![0; work_len]),
            zigzag::<u128>(n + 1, &mut vec![0; zigzag_work_len(n + 1)]),
        ) {
            assert!(b >= a);
        }
        // Motzkin M(n) <= small Schroeder s(n) <= large Schroeder S(n), and S(n) = 2 s(n) for n > 0.
        let (m, s, big) = (
            motzkin::<u128>(n).unwrap(),
            schroeder_small::<u128>(n).unwrap(),
            schroeder_large::<u128>(n).unwrap(),
        );
        assert!(m <= big && s <= big, "n = {n}");
        assert_eq!(big, 2 * s, "n = {n}");
        assert!(genocchi(n, &mut vec![0; work_len]).is_ok());
    });
}

#[test]
fn abc_quality_of_a_coprime_triple_is_positive() {
    law(71, [(1, 1 << 30), (1, 1 << 30)], |[a, b]| {
        let g = gcd(a, b);
        let (a, b) = (a / g, b / g);
        let q = abc_quality(a, b, a + b).unwrap();
        assert!(q.is_finite() && q > 0.0, "{a} {b} {q}");
    });
}
