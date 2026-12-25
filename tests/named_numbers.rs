//! Named numbers (Motzkin, Schroeder, zigzag, Bernoulli, Genocchi) and `prime_count`, checked
//! against `tests/generated/named_numbers.tsv` (made by `tools/oracle/gen_named_numbers.py`, exact
//! integers and fractions, no code shared with the crate) and against brute-force counts.

use ricemath_sequences::combinatorial::{
    bernoulli, genocchi, motzkin, schroeder_large, schroeder_small, zigzag, zigzag_work_len,
};
use ricemath_sequences::primes::{is_prime, nth_prime, prime_count, prime_count_work_len};
use ricemath_sequences::{Error, bell};
use std::collections::BTreeMap;
use std::fs;

type Table = BTreeMap<String, Vec<(u64, String)>>;

fn table() -> Table {
    let text = fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/generated/named_numbers.tsv"
    ))
    .expect("named_numbers.tsv");
    let mut t = Table::new();
    for l in text.lines().filter(|l| !l.starts_with('#')).skip(1) {
        let f: Vec<&str> = l.split('\t').collect();
        assert_eq!(f.len(), 3, "{l}");
        t.entry(f[0].to_string())
            .or_default()
            .push((f[1].parse().expect("n"), f[2].to_string()));
    }
    t
}

/// Check one unsigned sequence for `u64` and `u128`: equal when it fits, else `Overflow`.
fn check_uint(name: &str, f: &dyn Fn(u32, bool) -> (Result<u64, Error>, Result<u128, Error>)) {
    let t = table();
    let rows = t.get(name).expect("rows");
    let (mut last64, mut last128) = (0, 0);
    for (n, v) in rows {
        let n = u32::try_from(*n).unwrap();
        let (a, b) = f(n, true);
        match v.parse::<u64>() {
            Ok(x) => {
                assert_eq!(a, Ok(x), "{name} u64 {n}");
                last64 = n;
            }
            Err(_) => assert!(matches!(a, Err(Error::Overflow { .. })), "{name} u64 {n}"),
        }
        match v.parse::<u128>() {
            Ok(x) => {
                assert_eq!(b, Ok(x), "{name} u128 {n}");
                last128 = n;
            }
            Err(_) => assert!(matches!(b, Err(Error::Overflow { .. })), "{name} u128 {n}"),
        }
    }
    assert!(
        last64 > 15 && last128 > last64,
        "{name}: {last64} {last128}"
    );
    assert!(
        usize::try_from(last128).unwrap() + 1 < rows.len(),
        "table too short for {name}"
    );
}

#[test]
fn motzkin_matches_oracle_and_overflows() {
    check_uint("motzkin", &|n, _| (motzkin::<u64>(n), motzkin::<u128>(n)));
    assert_eq!(motzkin::<u64>(9).unwrap(), 835);
}

#[test]
fn schroeder_matches_oracle_and_overflows() {
    check_uint("schroeder_large", &|n, _| {
        (schroeder_large::<u64>(n), schroeder_large::<u128>(n))
    });
    check_uint("schroeder_small", &|n, _| {
        (schroeder_small::<u64>(n), schroeder_small::<u128>(n))
    });
    assert_eq!(schroeder_small::<u64>(0).unwrap(), 1);
}

#[test]
fn zigzag_matches_oracle_and_overflows() {
    let mut w = [0u128; 400];
    check_uint("zigzag", &|n, _| {
        let mut w1 = [0u128; 400];
        (zigzag::<u64>(n, &mut w1), zigzag::<u128>(n, &mut w1))
    });
    assert_eq!(zigzag::<u64>(10, &mut w).unwrap(), 50521);
}

#[test]
fn zigzag_short_work_is_invalid() {
    let mut w = [0u128; 11];
    assert_eq!(zigzag_work_len(5), 12);
    assert!(matches!(
        zigzag::<u64>(5, &mut w),
        Err(Error::InvalidInput { name: "work", .. })
    ));
    assert!(matches!(
        bernoulli(10, &mut w[..3]),
        Err(Error::InvalidInput { name: "work", .. })
    ));
    assert!(matches!(
        genocchi(10, &mut w[..3]),
        Err(Error::InvalidInput { name: "work", .. })
    ));
}

#[test]
fn bernoulli_and_genocchi_match_oracle() {
    let t = table();
    let mut w = [0u128; 400];
    let mut ok_b = 0;
    for (n, v) in t.get("bernoulli").unwrap() {
        let n = u32::try_from(*n).unwrap();
        let (a, b) = v.split_once('/').unwrap();
        match bernoulli(n, &mut w) {
            Ok(got) => {
                assert_eq!(
                    got,
                    (a.parse::<i128>().unwrap(), b.parse::<u128>().unwrap()),
                    "B_{n}"
                );
                ok_b = n;
            }
            Err(e) => assert!(matches!(e, Error::Overflow { .. }), "B_{n}"),
        }
    }
    assert!(ok_b >= 30, "{ok_b}");
    assert_eq!(bernoulli(16, &mut w).unwrap(), (-3617, 510));
    assert!(matches!(bernoulli(64, &mut w), Err(Error::Overflow { .. })));
    let mut ok_g = 0;
    for (n, v) in t.get("genocchi").unwrap() {
        let n = u32::try_from(*n).unwrap();
        match genocchi(n, &mut w) {
            Ok(got) => {
                assert_eq!(got, v.parse::<i128>().unwrap(), "G_{n}");
                ok_g = n;
            }
            Err(e) => assert!(matches!(e, Error::Overflow { .. }), "G_{n}"),
        }
    }
    assert!(ok_g >= 30, "{ok_g}");
    let first: Vec<i128> = (1..=10).map(|n| genocchi(n, &mut w).unwrap()).collect();
    assert_eq!(first, [1, -1, 0, 1, 0, -3, 0, 17, 0, -155]);
}

/// Count Motzkin paths of length `n` by walking all step sequences.
fn motzkin_paths(n: u32, h: i32) -> u64 {
    if n == 0 {
        return u64::from(h == 0);
    }
    let mut c = motzkin_paths(n - 1, h) + motzkin_paths(n - 1, h + 1);
    if h > 0 {
        c += motzkin_paths(n - 1, h - 1);
    }
    c
}

/// Count paths (0,0) to (n,n) with steps E, N, D that stay on or below the diagonal.
fn schroeder_paths(n: i32, x: i32, y: i32) -> u64 {
    if x > n || y > n || y > x {
        return 0;
    }
    if x == n && y == n {
        return 1;
    }
    schroeder_paths(n, x + 1, y) + schroeder_paths(n, x, y + 1) + schroeder_paths(n, x + 1, y + 1)
}

/// Count permutations of `0..n` with `a0 < a1 > a2 < ...` by extending partial permutations.
fn alternating(n: usize, cur: &mut Vec<usize>, used: &mut Vec<bool>) -> u64 {
    if cur.len() == n {
        return 1;
    }
    let mut c = 0;
    for v in 0..n {
        if used[v] {
            continue;
        }
        if !cur.is_empty() {
            let prev = cur[cur.len() - 1];
            let up = cur.len() % 2 == 1;
            if (up && v < prev) || (!up && v > prev) {
                continue;
            }
        }
        used[v] = true;
        cur.push(v);
        c += alternating(n, cur, used);
        cur.pop();
        used[v] = false;
    }
    c
}

#[test]
fn brute_force_counts_agree_to_n_8() {
    let mut w = [0u128; 40];
    for n in 0..=8u32 {
        assert_eq!(
            motzkin::<u64>(n).unwrap(),
            motzkin_paths(n, 0),
            "motzkin {n}"
        );
        let m = i32::try_from(n).unwrap();
        assert_eq!(
            schroeder_large::<u64>(n).unwrap(),
            schroeder_paths(m, 0, 0),
            "schroeder {n}"
        );
        let nn = usize::try_from(n).unwrap();
        let alt = alternating(nn, &mut Vec::new(), &mut vec![false; nn]);
        let alt = if n >= 2 { alt } else { 1 };
        // Up-down permutations of n elements: zigzag(n) (the n = 0 and 1 cases count one).
        assert_eq!(zigzag::<u64>(n, &mut w).unwrap(), alt, "zigzag {n}");
    }
    assert_eq!(bell::<u64>(3).unwrap(), 5);
}

#[test]
fn prime_count_matches_is_prime_to_a_million() {
    let mut w = vec![0u64; prime_count_work_len(1_000_000)];
    let mut count = 0;
    for x in 0..=1_000_000u64 {
        if is_prime(x) {
            count += 1;
        }
        if x < 300 || x % 9973 == 0 || x == 1_000_000 {
            assert_eq!(prime_count(x, &mut w), Ok(count), "x = {x}");
        }
    }
}

#[test]
fn prime_count_inverts_nth_prime() {
    let mut w = vec![0u64; prime_count_work_len(200_000)];
    for n in (1..=2000u32).chain([5000, 10_000, 17_984]) {
        let p = nth_prime(n).unwrap();
        assert_eq!(prime_count(p, &mut w), Ok(u64::from(n)), "n = {n}");
        assert_eq!(prime_count(p - 1, &mut w), Ok(u64::from(n) - 1), "n = {n}");
    }
}

#[test]
fn prime_count_matches_oracle_to_1e10() {
    let t = table();
    for (x, v) in t.get("prime_count").unwrap() {
        let mut w = vec![0u64; prime_count_work_len(*x)];
        assert_eq!(prime_count(*x, &mut w), Ok(v.parse().unwrap()), "x = {x}");
    }
}

#[test]
fn prime_count_short_work_is_invalid() {
    let mut w = [0u64; 21];
    assert_eq!(prime_count_work_len(100), 22);
    assert!(matches!(
        prime_count(100, &mut w),
        Err(Error::InvalidInput { name: "work", .. })
    ));
    assert_eq!(prime_count(1, &mut []), Ok(0));
}

#[test]
fn work_lengths_match_oracle() {
    let t = table();
    for (n, v) in t.get("zigzag_work_len").unwrap() {
        assert_eq!(
            zigzag_work_len(u32::try_from(*n).unwrap()),
            v.parse::<usize>().unwrap()
        );
    }
    for (x, v) in t.get("prime_count_work_len").unwrap() {
        assert_eq!(
            prime_count_work_len(*x),
            v.parse::<usize>().unwrap(),
            "x = {x}"
        );
    }
}
