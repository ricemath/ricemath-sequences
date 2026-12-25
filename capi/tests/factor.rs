//! The C exports of the factor module, checked against the Rust functions and the check values of
//! `docs/expansion/factor-and-wide-primes.md`.
#![cfg(test)]
use ricemath_sequences_capi::*;

fn detail() -> RmSequencesErrorDetail {
    // SAFETY: the detail struct holds plain integers, floats and byte arrays; zero is valid.
    unsafe { core::mem::zeroed() }
}

// Given 2^127 - 1, 2^64 + 1 and 97, when is_prime_u128 runs, then it gives 2, 0 and 1.
#[test]
fn is_prime_u128_codes() {
    let mut d = detail();
    for (n, want) in [((1_u128 << 127) - 1, 2), ((1_u128 << 64) + 1, 0), (97, 1)] {
        let mut out = -1;
        // SAFETY: valid outputs.
        let code = unsafe { rm_sequences_is_prime_u128(n, &raw mut out, &raw mut d) };
        assert_eq!((code, out), (0, want));
    }
}

// Given u64::MAX, when factor runs, then the seven known primes come back with exponent 1.
#[test]
fn factor_u64_max() {
    let (mut p, mut e, mut w, mut d) = ([0_u64; 16], [0_u32; 16], 0_usize, detail());
    // SAFETY: valid buffers of 16 entries.
    let code = unsafe {
        rm_sequences_factor(
            u64::MAX,
            p.as_mut_ptr(),
            e.as_mut_ptr(),
            16,
            &raw mut w,
            &raw mut d,
        )
    };
    assert_eq!(code, 0);
    assert_eq!(&p[..w], &[3, 5, 17, 257, 641, 65537, 6_700_417]);
    assert_eq!(&e[..w], &[1; 7]);
}

// Given n = 0 and a short buffer, when factor runs, then the code is an invalid-input error.
#[test]
fn factor_invalid_inputs() {
    let (mut p, mut e, mut w, mut d) = ([0_u64; 1], [0_u32; 1], 0_usize, detail());
    // SAFETY: valid buffers of 1 entry.
    let zero = unsafe {
        rm_sequences_factor(0, p.as_mut_ptr(), e.as_mut_ptr(), 1, &raw mut w, &raw mut d)
    };
    assert_eq!(rm_sequences_error_kind(zero), RM_SEQUENCES_INVALID_INPUT);
    // SAFETY: as above.
    let short = unsafe {
        rm_sequences_factor(
            30,
            p.as_mut_ptr(),
            e.as_mut_ptr(),
            1,
            &raw mut w,
            &raw mut d,
        )
    };
    assert_eq!(rm_sequences_error_kind(short), RM_SEQUENCES_INVALID_INPUT);
}

// Given 2^100, when factor_u128 runs, then the pair is (2, 100) and rest is 1.
#[test]
fn factor_u128_power_of_two() {
    let (mut p, mut e, mut w, mut r, mut d) = ([0_u128; 4], [0_u32; 4], 0_usize, 0_u128, detail());
    // SAFETY: valid buffers of 4 entries.
    let code = unsafe {
        rm_sequences_factor_u128(
            1_u128 << 100,
            1000,
            p.as_mut_ptr(),
            e.as_mut_ptr(),
            4,
            &raw mut w,
            &raw mut r,
            &raw mut d,
        )
    };
    assert_eq!((code, w, p[0], e[0], r), (0, 1, 2, 100, 1));
}

// Given 2^64 and 0, when radical runs, then it gives 2 and an invalid-input error.
#[test]
fn radical_values_and_error() {
    let (mut out, mut d) = (0_u64, detail());
    // SAFETY: valid output.
    let first = unsafe { rm_sequences_radical(1 << 63, &raw mut out, &raw mut d) };
    assert_eq!(first, 0);
    assert_eq!(out, 2);
    // SAFETY: as above.
    let code = unsafe { rm_sequences_radical(0, &raw mut out, &raw mut d) };
    assert_eq!(rm_sequences_error_kind(code), RM_SEQUENCES_INVALID_INPUT);
}

// Given 2 + 3^10 * 109 = 23^5, when abc_quality runs, then it is 1.62991168413 within 1e-10.
#[test]
fn abc_quality_check_value() {
    let (mut q, mut d) = (0.0_f64, detail());
    // SAFETY: valid output.
    let code =
        unsafe { rm_sequences_abc_quality(2, 59_049 * 109, 6_436_343, &raw mut q, &raw mut d) };
    assert_eq!(code, 0);
    assert!((q - 1.629_911_684_13).abs() < 1e-10);
    // SAFETY: as above.
    let bad = unsafe { rm_sequences_abc_quality(0, 1, 1, &raw mut q, &raw mut d) };
    assert_eq!(rm_sequences_error_kind(bad), RM_SEQUENCES_INVALID_INPUT);
}
