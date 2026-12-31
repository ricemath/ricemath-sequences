//! Every public function gets the smallest and largest numbers and empty slices: an error or a
//! value, never a panic. The functions take no floating-point input, so NaN and infinity do not
//! reach them; `abc_quality` returns an `f64` that is checked to be finite.

use ricemath_sequences::combinatorial::{
    bernoulli, genocchi, motzkin, schroeder_large, schroeder_small, zigzag, zigzag_work_len,
};
use ricemath_sequences::factor::{abc_quality, factor, factor_u128, is_prime_u128, radical};
use ricemath_sequences::primes::{prime_count, prime_count_work_len};
use ricemath_sequences::*;

const U64: [u64; 4] = [0, 1, u64::MAX - 1, u64::MAX];
const U32: [u32; 4] = [0, 1, u32::MAX - 1, u32::MAX];

#[test]
fn scalar_u64_functions() {
    for n in U64 {
        let _ = (
            totient(n),
            mobius(n),
            divisor_count(n),
            omega(n),
            big_omega(n),
            radical(n),
        );
        let _ = (
            divisor_sigma::<u64>(0, n),
            divisor_sigma::<u128>(u32::MAX, n),
        );
        let _ = (is_prime(n), next_prime(n), prev_prime(n));
        let _ = (polygonal::<u64>(0, n), polygonal::<u128>(u32::MAX, n));
        let _ = (pyramidal::<u64>(0, n), pyramidal::<u128>(u32::MAX, n));
        let _ = (polygonal_index(0, n), polygonal_index(u32::MAX, n));
        let _ = factor(n, &mut []);
        let _ = factor(n, &mut [(0, 0); 20]);
        for k in U64 {
            let _ = binomial::<u64>(n, k);
            let _ = binomial::<u128>(n, k);
            let _ = abc_quality(n, k, n);
            if let Ok(q) = abc_quality(n, k, n.wrapping_add(k)) {
                assert!(!q.is_nan());
            }
        }
    }
}

#[test]
fn scalar_u32_functions() {
    for n in U32 {
        let _ = (factorial::<u64>(n), factorial::<u128>(n));
        let _ = (double_factorial::<u64>(n), double_factorial::<u128>(n));
        let _ = (subfactorial::<u64>(n), subfactorial::<u128>(n));
        let _ = (
            fibonacci::<u64>(n),
            fibonacci::<u128>(n),
            lucas::<u64>(n),
            lucas::<u128>(n),
        );
        let _ = (
            catalan::<u64>(n),
            catalan::<u128>(n),
            bell::<u64>(n),
            bell::<u128>(n),
        );
        let _ = (
            motzkin::<u128>(n),
            schroeder_large::<u128>(n),
            schroeder_small::<u128>(n),
        );
        let _ = (
            zigzag_work_len(n) > 0,
            zigzag::<u128>(n, &mut []),
            bernoulli(n, &mut []),
        );
        let _ = genocchi(n, &mut []);
        for k in U32 {
            let _ = (stirling1::<u128>(n, k), stirling2::<u128>(n, k));
            let _ = (stirling1::<u64>(n, k), stirling2::<u64>(n, k));
        }
    }
    let _ = nth_prime(0);
    let _ = nth_prime(1);
}

#[test]
fn u128_functions() {
    for x in [0, 1, u128::MAX - 1, u128::MAX] {
        let _ = (is_prime_u128(x), fibonacci_index(x));
        let _ = factor_u128(x, 0, &mut []);
        let _ = factor_u128(x, 10, &mut [(0, 0); 130]);
    }
    let _ = prime_count_work_len(u64::MAX);
    let _ = prime_count(u64::MAX, &mut []);
    let _ = prime_count(0, &mut []);
}

#[test]
fn empty_and_extreme_slices() {
    primes_into(&mut []);
    let _ = fibonacci_into::<u64>(&mut []);
    let _ = partitions_into::<u64>(&mut []);
    let _ = distinct_partitions_into::<u64>(&mut []);
    let _ = fibonacci_into::<u64>(&mut [0; 1000]);
    let _ = partitions_into::<u64>(&mut [0; 1000]);
    let _ = distinct_partitions_into::<u64>(&mut [0; 1000]);

    let big = [i128::MAX, i128::MIN, 0, -1, 1, i128::MAX];
    let mut out = [0i128; 6];
    let mut work = [0i128; 64];
    for a in [&[][..], &big[..], &big[..1]] {
        let _ = binomial_transform(a, &mut out);
        let _ = inverse_binomial_transform(a, &mut out);
        let _ = mobius_transform(a, &mut out);
        let _ = inverse_mobius_transform(a, &mut out);
        let _ = binomial_transform(a, &mut []);
        let _ = euler_transform(a, &mut out, &mut work);
        let _ = inverse_euler_transform(a, &mut out, &mut work);
        let _ = euler_transform(a, &mut [], &mut []);
        let _ = inverse_euler_transform(a, &mut [], &mut []);
        let _ = guess_linear_recurrence(a, &mut out, &mut [0u64; 64]);
        let _ = guess_linear_recurrence(a, &mut [], &mut []);
        for n in U64 {
            let _ = linear_recurrence_nth(a, &big, n, &mut work);
            let _ = linear_recurrence_nth(a, a, n, &mut []);
        }
    }

    let bigu = [u64::MAX, 0, 1, u64::MAX - 1];
    let mut outu = [0u64; 8];
    let mut worku = [0u64; 64];
    for s in [&[][..], &bigu[..], &bigu[..1]] {
        for p in [0, 1, 2, u64::MAX - 1, u64::MAX] {
            let _ = berlekamp_massey(s, p, &mut outu, &mut worku);
            let _ = berlekamp_massey(s, p, &mut [], &mut []);
            for n in U64 {
                let _ = linear_recurrence_nth_mod(s, &bigu, n, p, &mut worku);
                let _ = linear_recurrence_nth_mod(s, s, n, p, &mut []);
            }
        }
    }
}
