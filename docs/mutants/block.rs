
#[cfg(test)]
mod mutant_tests {
    use super::*;

    fn fac(n: u64) -> Vec<(u64, u32)> {
        let mut out: Factors = [(0, 0); MAX_FACTORS];
        let k = factor(n, &mut out);
        out[..k].to_vec()
    }

    #[test]
    fn gcd_values() {
        assert_eq!(gcd(12, 18), 6);
        assert_eq!(gcd(18, 12), 6);
        assert_eq!(gcd(7, 7), 7);
        assert_eq!(gcd(1 << 100, 1 << 64), 1 << 64);
        assert_eq!(gcd(3 * 5 * 7, 5 * 7 * 11), 35);
        assert_eq!(gcd(0, 0), 0);
        assert_eq!(gcd(u128::MAX, u128::MAX - 1), 1);
    }

    #[test]
    fn pow_mod_edges() {
        assert_eq!(pow_mod(5, 0, 1), 0);
        assert_eq!(pow_mod(5, 0, 7), 1);
        assert_eq!(pow_mod(0, 0, 7), 1);
        assert_eq!(pow_mod(3, 4, 1000), 81);
        assert_eq!(pow_mod(2, 64, u64::MAX), 1);
    }

    #[test]
    fn is_prime_boundaries() {
        assert!(!is_prime(0) && !is_prime(1));
        assert!(is_prime(2) && is_prime(47) && is_prime(53));
        assert!(is_prime(2399) && !is_prime(2401) && is_prime(2411));
        assert!(!is_prime(49 * 53) && !is_prime(53 * 53) && !is_prime(97 * 97));
        assert!(!is_prime(2047));
        assert!(!is_prime(3_215_031_751));
        assert!(is_prime(1_000_000_007));
        assert!(is_prime(18_446_744_073_709_551_557));
        assert!(!is_prime(u64::MAX));
    }

    #[test]
    fn rho_divisor_is_nontrivial() {
        for (p, q) in [(1009_u64, 1013_u64), (1_000_003, 1_000_033), (4_294_967_291, 4_294_967_279), (10007, 10009)] {
            let n = p * q;
            let g = rho_divisor(n);
            assert!(g == p || g == q, "n={n} g={g}");
        }
        let n = 1009 * 1009 * 1013;
        let g = rho_divisor(n);
        assert!(g > 1 && g < n && n % g == 0);
    }

    #[test]
    fn push_orders_and_merges() {
        let mut out: Factors = [(0, 0); MAX_FACTORS];
        let mut len = 0;
        push(&mut out, &mut len, 5, 1);
        push(&mut out, &mut len, 2, 3);
        push(&mut out, &mut len, 11, 2);
        push(&mut out, &mut len, 5, 4);
        push(&mut out, &mut len, 7, 1);
        assert_eq!(len, 4);
        assert_eq!(&out[..4], &[(2, 3), (5, 5), (7, 1), (11, 2)]);
        let mut out: Factors = [(0, 0); MAX_FACTORS];
        let mut len = 0;
        for p in SMALL_PRIMES.iter().rev() {
            push(&mut out, &mut len, *p, 1);
        }
        assert_eq!(len, MAX_FACTORS);
        for (i, p) in SMALL_PRIMES.iter().enumerate() {
            assert_eq!(out[i], (*p, 1));
        }
        push(&mut out, &mut len, 47, 2);
        assert_eq!(len, MAX_FACTORS);
        assert_eq!(out[14], (47, 3));
        let mut out: Factors = [(9, 9); MAX_FACTORS];
        let mut len = 0;
        push(&mut out, &mut len, 9, 1);
        assert_eq!((len, out[0]), (1, (9, 1)));
        push(&mut out, &mut len, 3, 1);
        assert_eq!((len, out[0], out[1]), (2, (3, 1), (9, 1)));
    }

    #[test]
    fn factor_values() {
        assert!(fac(0).is_empty() && fac(1).is_empty());
        assert_eq!(fac(2), [(2, 1)]);
        assert_eq!(fac(9), [(3, 2)]);
        assert_eq!(fac(25), [(5, 2)]);
        assert_eq!(fac(15), [(3, 1), (5, 1)]);
        assert_eq!(fac(1 << 63), [(2, 63)]);
        assert_eq!(fac(2 * 3 * 3 * 5 * 5 * 5 * 7), [(2, 1), (3, 2), (5, 3), (7, 1)]);
        assert_eq!(fac(997 * 997), [(997, 2)]);
        assert_eq!(fac(991 * 997), [(991, 1), (997, 1)]);
        assert_eq!(fac(1009 * 1009), [(1009, 2)]);
        assert_eq!(fac(1009 * 1013), [(1009, 1), (1013, 1)]);
        assert_eq!(fac(1009 * 1009 * 1013), [(1009, 2), (1013, 1)]);
        assert_eq!(fac(1009 * 1013 * 1019), [(1009, 1), (1013, 1), (1019, 1)]);
        assert_eq!(fac(1009 * 1013 * 1013 * 1019 * 1021), [(1009, 1), (1013, 2), (1019, 1), (1021, 1)]);
        assert_eq!(fac(4_294_967_291 * 4_294_967_279), [(4_294_967_279, 1), (4_294_967_291, 1)]);
        assert_eq!(fac(18_446_744_073_709_551_557), [(18_446_744_073_709_551_557, 1)]);
        assert_eq!(fac(4_294_967_291 * 4_294_967_291), [(4_294_967_291, 2)]);
        let primorial: u64 = SMALL_PRIMES.iter().product();
        assert_eq!(fac(primorial).len(), 15);
        assert_eq!(fac(1009_u64.pow(5)), [(1009, 5)]);
        assert_eq!(fac(1009_u64.pow(4) * 3), [(3, 1), (1009, 4)]);
        assert_eq!(fac(1009_u64.pow(2) * 1013_u64.pow(2)), [(1009, 2), (1013, 2)]);
    }
}
