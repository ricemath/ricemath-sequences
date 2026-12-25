//! The C exports of the named numbers and the prime count, replayed on the common reference file
//! `tests/generated/named_numbers.tsv`. Every result is exact, so there is no tolerance.
#![cfg(test)]
use ricemath_sequences_capi::*;
use std::{collections::BTreeMap, fs};

type Table = BTreeMap<String, Vec<(u64, String)>>;

fn table() -> Table {
    let text = fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../tests/generated/named_numbers.tsv"
    ))
    .expect("named_numbers.tsv");
    let mut t = Table::new();
    for l in text.lines().filter(|l| !l.starts_with('#')).skip(1) {
        let f: Vec<&str> = l.split('\t').collect();
        t.entry(f[0].to_string())
            .or_default()
            .push((f[1].parse().unwrap(), f[2].to_string()));
    }
    t
}

type F64 = unsafe extern "C" fn(u32, *mut u64, *mut RmSequencesErrorDetail) -> i32;
type F128 = unsafe extern "C" fn(u32, *mut u128, *mut RmSequencesErrorDetail) -> i32;

fn detail() -> RmSequencesErrorDetail {
    // SAFETY: the detail struct holds plain integers, floats and byte arrays; zero is valid.
    unsafe { core::mem::zeroed() }
}

// Given the reference rows, when a scalar export runs, then it equals the row or reports overflow.
#[test]
fn unsigned_exports_match_reference() {
    let t = table();
    let cases: [(&str, F64, F128); 3] = [
        ("motzkin", rm_sequences_motzkin, rm_sequences_motzkin_u128),
        (
            "schroeder_large",
            rm_sequences_schroeder_large,
            rm_sequences_schroeder_large_u128,
        ),
        (
            "schroeder_small",
            rm_sequences_schroeder_small,
            rm_sequences_schroeder_small_u128,
        ),
    ];
    for (name, f64_, f128) in cases {
        let (mut ok64, mut ok128) = (0, 0);
        for (n, v) in &t[name] {
            let n = u32::try_from(*n).unwrap();
            let (mut a, mut b, mut d) = (0_u64, 0_u128, detail());
            // SAFETY: the outputs are valid and writable.
            let c64 = unsafe { f64_(n, &raw mut a, &raw mut d) };
            // SAFETY: as above.
            let c128 = unsafe { f128(n, &raw mut b, &raw mut d) };
            match v.parse::<u64>() {
                Ok(x) => {
                    assert_eq!((c64, a), (RM_SEQUENCES_OK, x), "{name} {n}");
                    ok64 += 1;
                }
                Err(_) => assert_eq!(c64 & 255, RM_SEQUENCES_OVERFLOW, "{name} {n}"),
            }
            match v.parse::<u128>() {
                Ok(x) => {
                    assert_eq!((c128, b), (RM_SEQUENCES_OK, x), "{name} {n}");
                    ok128 += 1;
                }
                Err(_) => assert_eq!(c128 & 255, RM_SEQUENCES_OVERFLOW, "{name} {n}"),
            }
        }
        assert!(ok64 > 20 && ok128 > ok64, "{name}");
    }
}

// Given the zigzag rows, when both widths run, then they equal the row or report overflow.
#[test]
fn zigzag_matches_reference() {
    let t = table();
    let mut w = [0_u128; 400];
    let mut d = detail();
    for (n, v) in &t["zigzag"] {
        let n = u32::try_from(*n).unwrap();
        let (mut a, mut b) = (0_u64, 0_u128);
        let len = 2 * (n as usize + 1);
        // SAFETY: work and the outputs are valid and writable.
        let c64 = unsafe { rm_sequences_zigzag(n, w.as_mut_ptr(), len, &raw mut a, &raw mut d) };
        // SAFETY: as above.
        let c128 =
            unsafe { rm_sequences_zigzag_u128(n, w.as_mut_ptr(), len, &raw mut b, &raw mut d) };
        match v.parse::<u64>() {
            Ok(x) => assert_eq!((c64, a), (RM_SEQUENCES_OK, x), "zigzag {n}"),
            Err(_) => assert_eq!(c64 & 255, RM_SEQUENCES_OVERFLOW, "zigzag {n}"),
        }
        match v.parse::<u128>() {
            Ok(x) => assert_eq!((c128, b), (RM_SEQUENCES_OK, x), "zigzag {n}"),
            Err(_) => assert_eq!(c128 & 255, RM_SEQUENCES_OVERFLOW, "zigzag {n}"),
        }
    }
    for (n, v) in &t["zigzag_work_len"] {
        let mut out = 0_usize;
        // SAFETY: the output is valid and writable.
        let code = unsafe {
            rm_sequences_zigzag_work_len(u32::try_from(*n).unwrap(), &raw mut out, &raw mut d)
        };
        assert_eq!((code, out.to_string()), (RM_SEQUENCES_OK, v.clone()));
    }
}

// Given the Bernoulli and Genocchi rows, when the exports run, then they equal the row or overflow.
#[test]
fn bernoulli_and_genocchi_match_reference() {
    let t = table();
    let mut w = [0_u128; 400];
    let mut d = detail();
    for (n, v) in &t["bernoulli"] {
        let n = u32::try_from(*n).unwrap();
        let (mut num, mut den) = (0_i128, 0_u128);
        // SAFETY: work and the outputs are valid and writable.
        let code = unsafe {
            rm_sequences_bernoulli(
                n,
                w.as_mut_ptr(),
                2 * (n as usize + 1),
                &raw mut num,
                &raw mut den,
                &raw mut d,
            )
        };
        if code == RM_SEQUENCES_OK {
            assert_eq!(format!("{num}/{den}"), *v, "B {n}");
        } else {
            assert_eq!(code & 255, RM_SEQUENCES_OVERFLOW, "B {n}");
        }
    }
    for (n, v) in &t["genocchi"] {
        let n = u32::try_from(*n).unwrap();
        let mut g = 0_i128;
        // SAFETY: work and the output are valid and writable.
        let code = unsafe {
            rm_sequences_genocchi(
                n,
                w.as_mut_ptr(),
                2 * (n as usize + 1),
                &raw mut g,
                &raw mut d,
            )
        };
        if code == RM_SEQUENCES_OK {
            assert_eq!(g.to_string(), *v, "G {n}");
        } else {
            assert_eq!(code & 255, RM_SEQUENCES_OVERFLOW, "G {n}");
        }
    }
}

// Given the prime-count rows, when the export runs, then it equals the row.
#[test]
fn prime_count_matches_reference() {
    let t = table();
    let mut d = detail();
    for (x, v) in &t["prime_count"] {
        let mut len = 0_usize;
        // SAFETY: the output is valid and writable.
        assert_eq!(
            // SAFETY: the output is valid and writable.
            unsafe { rm_sequences_prime_count_work_len(*x, &raw mut len, &raw mut d) },
            RM_SEQUENCES_OK
        );
        let mut w = vec![0_u64; len];
        let mut out = 0_u64;
        // SAFETY: work and the output are valid and writable.
        let code =
            unsafe { rm_sequences_prime_count(*x, w.as_mut_ptr(), len, &raw mut out, &raw mut d) };
        assert_eq!(
            (code, out.to_string()),
            (RM_SEQUENCES_OK, v.clone()),
            "x {x}"
        );
    }
}

// Given a short work buffer or a null pointer, when an export runs, then it reports the error.
#[test]
fn invalid_input_is_reported() {
    let mut d = detail();
    let mut w = [0_u64; 1];
    let mut out = 0_u64;
    // SAFETY: the pointers are valid; the work buffer is deliberately too short.
    let code =
        unsafe { rm_sequences_prime_count(100, w.as_mut_ptr(), 1, &raw mut out, &raw mut d) };
    assert_eq!(code & 255, RM_SEQUENCES_INVALID_INPUT);
    assert_eq!(d.code, code);
    // SAFETY: a null output is rejected before use.
    let code = unsafe { rm_sequences_motzkin(5, core::ptr::null_mut(), &raw mut d) };
    assert_eq!(code & 255, RM_SEQUENCES_NULL_POINTER);
    let mut wz = [0_u128; 2];
    let mut z = 0_u64;
    // SAFETY: the pointers are valid; the work buffer is deliberately too short.
    let code = unsafe { rm_sequences_zigzag(10, wz.as_mut_ptr(), 2, &raw mut z, &raw mut d) };
    assert_eq!(code & 255, RM_SEQUENCES_INVALID_INPUT);
}
