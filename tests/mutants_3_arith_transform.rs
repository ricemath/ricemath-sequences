//! Boundary tests for the functions behind `arith`, `transform`, `combinatorial`, `fibonacci`,
//! `berlekamp_massey` and `elementary`. Reference values come from exact mathematics
//! (identities and definitions), not from a copy of the code under test.
use ricemath_sequences::*;

#[test]
fn totient_of_prime_powers_and_products_matches_the_definition() {
    // phi(p^e) = p^(e-1) (p - 1); phi is multiplicative on coprime factors.
    let p = 1_000_003_u64;
    assert_eq!(totient(p).unwrap(), p - 1);
    assert_eq!(totient(p * p).unwrap(), p * (p - 1));
    let q = 1_000_033_u64;
    assert_eq!(totient(p * q).unwrap(), (p - 1) * (q - 1));
    assert_eq!(omega(p * q).unwrap(), 2);
    assert_eq!(big_omega(p * p).unwrap(), 2);
    assert_eq!(omega(p * p).unwrap(), 1);
    assert_eq!(mobius(p * q).unwrap(), 1);
    assert_eq!(mobius(p * p).unwrap(), 0);
}

#[test]
fn factor_of_a_square_of_a_large_prime_and_of_a_semiprime() {
    let p = 4_294_967_291_u64; // the largest prime below 2^32
    assert!(is_prime(p));
    assert_eq!(omega(p).unwrap(), 1);
    let q = 4_294_967_279_u64;
    assert!(is_prime(q));
    assert_eq!(divisor_count(p * q).unwrap(), 4);
    assert_eq!(big_omega(p * q).unwrap(), 2);
}

#[test]
fn is_prime_at_the_trial_division_limit() {
    // 53 is the first prime above the small-prime table; 53^2 is the first square above it.
    assert!(is_prime(53));
    assert!(!is_prime(53 * 53));
    assert!(!is_prime(2401));
    assert!(is_prime(2_305_843_009_213_693_951)); // 2^61 - 1
    assert!(!is_prime(u64::MAX));
    assert!(!is_prime(0));
    assert!(!is_prime(1));
}

#[test]
fn fibonacci_index_at_a_term_and_between_terms() {
    for n in 0..=186_u32 {
        let f: u128 = fibonacci(n).unwrap();

        assert_eq!(fibonacci::<u128>(fibonacci_index(f).unwrap()).unwrap(), f);
        if f > 3 {
            assert_eq!(fibonacci_index(f - 1), None);
            assert_eq!(fibonacci_index(f + 1), None);
        }
    }
    assert_eq!(fibonacci_index(u128::MAX), None);
}

#[test]
fn catalan_overflow_boundary() {
    assert!(catalan::<u128>(1000).is_err());
    assert!(catalan::<u128>(1001).is_err());
    assert!(catalan::<u64>(u32::MAX).is_err());
    assert_eq!(catalan::<u64>(0).unwrap(), 1);
}

#[test]
fn double_factorial_small_and_odd() {
    assert_eq!(double_factorial::<u64>(0).unwrap(), 1);
    assert_eq!(double_factorial::<u64>(1).unwrap(), 1);
    assert_eq!(double_factorial::<u64>(7).unwrap(), 105);
    assert_eq!(double_factorial::<u64>(8).unwrap(), 384);
}

#[test]
fn binomial_transform_round_trip_at_the_length_limit() {
    let a: Vec<i128> = (0..8).map(|i| i128::from(i) - 3).collect();
    let (mut b, mut c) = (vec![0; 8], vec![0; 8]);
    binomial_transform(&a, &mut b).unwrap();
    inverse_binomial_transform(&b, &mut c).unwrap();
    assert_eq!(a, c);
    let long = vec![0_i128; 129];
    let mut out = vec![0_i128; 129];
    assert!(binomial_transform(&long, &mut out).is_err());
}

#[test]
fn berlekamp_massey_length_equals_sequence_size() {
    // 0, 0, 1 mod 7 needs a recurrence of length 3 (the whole sequence size).
    let mut out = [0_u64; 3];
    let mut work = [0_u64; 8];
    let l = berlekamp_massey(&[0, 0, 1], 7, &mut out, &mut work).unwrap();
    assert_eq!(l, 3);
}
