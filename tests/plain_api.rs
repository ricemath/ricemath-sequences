//! The plain calls and their results do not change: `tests/data/plain_api.tsv` has each call and its result.
//! `{:?}` of a value is the same text on each computer. The gate runs this test on each processor it has, so the
//! file also proves the same bits on all of them. After a wanted change run it with `WRITE_PINS=1`.

use core::fmt::Debug;
use ricemath_sequences::combinatorial::*;
use ricemath_sequences::factor::*;
use ricemath_sequences::primes::*;
use ricemath_sequences::*;
use std::collections::BTreeMap;

/// The call as text, and its result. A buffer that the call fills is a part of the result.
macro_rules! pins {
    ($($call:expr;)+) => { [$((stringify!($call), text(&$call))),+] };
}

fn text(value: &impl Debug) -> String {
    format!("{value:?}")
}

/// Runs a call that fills `out`, and returns both.
fn with<T: Clone, R>(out: &[T], call: impl FnOnce(&mut [T]) -> R) -> (R, Vec<T>) {
    let mut out = out.to_vec();
    (call(&mut out), out)
}

fn table(text: &str) -> BTreeMap<String, String> {
    text.lines()
        .filter_map(|line| line.split_once('\t'))
        .map(|(call, result)| (call.to_string(), result.to_string()))
        .collect()
}

/// The calls of `old` that are absent or have another result in `new`. A new call is not a change.
fn changes(old: &str, new: &str) -> Vec<String> {
    let new = table(new);
    table(old)
        .into_iter()
        .filter(|(call, result)| new.get(call) != Some(result))
        .map(|(call, result)| format!("{call}: was {result}, is {:?}", new.get(&call)))
        .collect()
}

fn arithmetic_calls() -> Vec<(&'static str, String)> {
    pins! {
        totient(600_851_475_143);
        totient(1_000_000_007 * 3);
        mobius(2_310);
        mobius(600_851_475_143);
        divisor_count(735_134_400);
        divisor_sigma::<u64>(1, 999_999_937 * 2);
        divisor_sigma::<u128>(3, 735_134_400);
        divisor_sigma::<u64>(0, 360_360);
        omega(30_030 * 17);
        big_omega(2_u64.pow(20) * 3 * 7);
        is_prime(1_000_000_007);
        is_prime(1_000_000_007 * 998_244_353);
        is_prime_u128(170_141_183_460_469_231_731_687_303_715_884_105_727);
        is_prime_u128(18_446_744_073_709_551_629 * 3);
        factor_from(600_851_475_143);
        factor_from(9_007_199_254_740_993);
        factor_u128_from(1_000_000_007 * 998_244_353 * 1_000_003, 1_000);
        radical(735_134_400);
        radical(999_999_937 * 4);
        abc_quality(2, 59_049 * 109, 23_u64.pow(5));
        abc_quality(3, 125, 128);
        abc_quality(1, 8, 9);
    }
    .to_vec()
}

fn factor_from(n: u64) -> (Result<usize, Error>, Vec<(u64, u32)>) {
    with(&[(0, 0); 16], |out| factor(n, out))
}

fn factor_u128_from(n: u128, steps: u64) -> (Result<Factored, Error>, Vec<(u128, u32)>) {
    with(&[(0, 0); 8], |out| factor_u128(n, steps, out))
}

fn combinatorial_calls() -> Vec<(&'static str, String)> {
    pins! {
        binomial::<u64>(60, 29);
        binomial::<u128>(130, 61);
        catalan::<u64>(33);
        catalan::<u128>(64);
        bell::<u64>(23);
        bell::<u128>(41);
        stirling1::<u64>(17, 5);
        stirling1::<u128>(31, 11);
        stirling2::<u64>(23, 7);
        stirling2::<u128>(33, 9);
        motzkin::<u64>(31);
        motzkin::<u128>(53);
        schroeder_large::<u64>(21);
        schroeder_small::<u128>(37);
        zigzag_work_len(27);
        zigzag_checked::<u64>(23);
        zigzag_checked::<u128>(33);
        bernoulli_checked(22);
        bernoulli_checked(31);
        genocchi_checked(19);
        genocchi_checked(26);
        factorial::<u64>(19);
        factorial::<u128>(33);
        double_factorial::<u64>(27);
        double_factorial::<u128>(47);
        subfactorial::<u64>(17);
        subfactorial::<u128>(31);
        polygonal::<u64>(7, 1_234_567);
        polygonal::<u128>(13, 98_765_432_101);
        pyramidal::<u64>(5, 4_321);
        pyramidal::<u128>(9, 3_000_001);
        polygonal_index(7, 1_234_567);
        polygonal_index(7, 1_234_566);
    }
    .to_vec()
}

fn zigzag_checked<T: Uint>(n: u32) -> Result<T, Error> {
    zigzag(n, &mut vec![0; zigzag_work_len(n)])
}

fn bernoulli_checked(n: u32) -> Result<(i128, u128), Error> {
    bernoulli(n, &mut vec![0; zigzag_work_len(n)])
}

fn genocchi_checked(n: u32) -> Result<i128, Error> {
    genocchi(n, &mut vec![0; zigzag_work_len(n)])
}

fn sequence_calls() -> Vec<(&'static str, String)> {
    pins! {
        fibonacci::<u64>(91);
        fibonacci::<u128>(171);
        lucas::<u64>(87);
        lucas::<u128>(167);
        with(&[0_u64; 9], |out| fibonacci_into(out));
        with(&[0_u128; 7], |out| fibonacci_into(out));
        fibonacci_index(12_586_269_025);
        fibonacci_index(12_586_269_026);
        with(&[0_u64; 25], |out| partitions_into(out));
        with(&[0_u128; 40], |out| distinct_partitions_into(out));
        with(&[0_u64; 12], |out| primes_into(out));
        next_prime(1_000_000_000_000);
        prev_prime(1_000_000_000_000);
        nth_prime(12_345);
        prime_count_pin(1_234_567);
        prime_count_work_len(1_234_567);
        berlekamp_pin(&[0, 1, 1, 2, 3, 5, 8, 13, 21, 34], 1_000_003);
        berlekamp_pin(&[3, 9, 27, 81, 243, 729, 2187], 998_244_353);
        linear_recurrence_nth(&[1, 1], &[0, 1], 150, &mut [0; 2]);
        linear_recurrence_nth(&[2, -3, 5], &[1, 4, 9], 61, &mut [0; 9]);
        linear_recurrence_nth_mod(&[1, 1], &[0, 1], 1_000_000_000_000, 1_000_000_007, &mut [0; 16]);
        linear_recurrence_nth_mod(&[3, 5, 7], &[1, 2, 3], 987_654_321, 998_244_353, &mut [0; 32]);
        guess_pin(&[1, 2, 5, 13, 34, 89, 233, 610, 1_597, 4_181]);
        guess_pin(&[2, 3, 7, 15, 31, 63, 127, 255, 511, 1_023, 2_047]);
    }
    .to_vec()
}

fn prime_count_pin(x: u64) -> Result<u64, Error> {
    prime_count(x, &mut vec![0; prime_count_work_len(x)])
}

fn berlekamp_pin(seq: &[u64], p: u64) -> (Result<usize, Error>, Vec<u64>) {
    with(&vec![0; seq.len()], |out| {
        berlekamp_massey(seq, p, out, &mut vec![0; 2 * seq.len() + 2])
    })
}

fn guess_pin(seq: &[i128]) -> (Result<Option<usize>, Error>, Vec<i128>) {
    with(&vec![0; seq.len()], |out| {
        guess_linear_recurrence(seq, out, &mut vec![0; 5 * seq.len() + 2])
    })
}

fn transform_calls() -> Vec<(&'static str, String)> {
    let a: [i128; 8] = [3, -7, 11, 2, -5, 13, 17, -19];
    pins! {
        with(&[0; 8], |out| binomial_transform(&a, out));
        with(&[0; 8], |out| inverse_binomial_transform(&a, out));
        with(&[0; 8], |out| mobius_transform(&a, out));
        with(&[0; 8], |out| inverse_mobius_transform(&a, out));
        with(&[0; 8], |out| euler_transform(&a, out, &mut [0; 8]));
        with(&[0; 8], |out| inverse_euler_transform(&a, out, &mut [0; 8]));
    }
    .to_vec()
}

fn calls() -> String {
    let mut out = String::new();
    let all = [
        arithmetic_calls(),
        combinatorial_calls(),
        sequence_calls(),
        transform_calls(),
    ];
    for (call, result) in all.concat() {
        let call: Vec<&str> = call.split_whitespace().collect();
        out += &(call.join(" ") + "\t" + &result + "\n");
    }
    out
}

#[test]
fn the_plain_calls_and_their_bits_are_unchanged() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/data/plain_api.tsv");
    if std::env::var_os("WRITE_PINS").is_some() {
        std::fs::write(path, calls()).unwrap();
    }
    let changed = changes(&std::fs::read_to_string(path).unwrap(), &calls());
    assert!(changed.is_empty(), "{}", changed.join("\n"));
}

#[test]
fn a_changed_or_absent_call_is_named() {
    assert_eq!(
        changes("f(1.0)\t2.0\n", "f(1.0)\t2.0\ng(1.0)\t3.0\n"),
        [""; 0]
    );
    for new in ["f(1.0)\t2.0000000000000004\n", ""] {
        assert!(changes("f(1.0)\t2.0\n", new)[0].starts_with("f(1.0): was 2.0"));
    }
}

// not here: error_kind: C-only helper of the C header, no Rust function
// not here: error_kind_name: C-only helper of the C header, no Rust function
// not here: version: C-only helper; the Rust constant VERSION is tested in src/lib.rs
// not here: motzkin_u128: C name of the u128 form of motzkin; the generic Rust function motzkin is called with u128 above
// not here: schroeder_large_u128: C name of the u128 form of schroeder_large; the generic Rust function schroeder_large is called with u128 above
// not here: schroeder_small_u128: C name of the u128 form of schroeder_small; the generic Rust function schroeder_small is called with u128 above
// not here: zigzag_u128: C name of the u128 form of zigzag; the generic Rust function zigzag is called with u128 above
