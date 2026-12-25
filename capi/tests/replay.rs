//! Fixture parity at the exported C boundary and independent concurrent callers.
#![cfg(test)]
use core::{ffi::c_char, fmt::Debug, str::FromStr};
use ricemath_sequences::{self as core_api, Error};
use ricemath_sequences_capi::{self as c_api, RmSequencesErrorDetail};
struct Row<'a> {
    name: &'a str,
    args: Vec<&'a str>,
}
impl Row<'_> {
    fn arg<T: FromStr>(&self, index: usize) -> T
    where
        T::Err: Debug,
    {
        self.args[index].parse().unwrap()
    }
    fn list<T: FromStr>(&self, index: usize) -> Vec<T>
    where
        T::Err: Debug,
    {
        let inner = self.args[index]
            .strip_prefix('[')
            .unwrap()
            .strip_suffix(']')
            .unwrap();
        if inner.is_empty() {
            Vec::new()
        } else {
            inner.split(',').map(|s| s.parse().unwrap()).collect()
        }
    }
}
fn rows() -> Vec<Row<'static>> {
    include_str!("../../tests/fixtures/values.tsv")
        .lines()
        .filter(|line| !line.starts_with('#') && !line.starts_with("function\t"))
        .map(|line| {
            let cells: Vec<_> = line.split('\t').collect();
            assert_eq!(cells.len(), 5);
            Row {
                name: cells[0],
                args: cells[1].split(';').collect(),
            }
        })
        .collect()
}
// Independent ABI positions (one-based), including pointer/length expansion.
const POSITIONS: &[(&str, &str, i32)] = &[
    (
        "totient mobius divisor_count omega big_omega nth_prime",
        "n",
        1,
    ),
    ("divisor_sigma", "n", 2),
    ("stirling1 stirling2", "n", 1),
    ("polygonal pyramidal polygonal_index", "s", 1),
    ("binomial_transform inverse_binomial_transform", "a", 1),
    (
        "binomial_transform inverse_binomial_transform mobius_transform inverse_mobius_transform euler_transform inverse_euler_transform",
        "out",
        3,
    ),
    (
        "euler_transform inverse_euler_transform guess_linear_recurrence",
        "work",
        5,
    ),
    ("guess_linear_recurrence", "out", 3),
    ("berlekamp_massey", "seq", 1),
    ("berlekamp_massey", "p", 3),
    ("berlekamp_massey", "out", 4),
    ("berlekamp_massey", "work", 6),
    (
        "linear_recurrence_nth linear_recurrence_nth_mod",
        "coeffs",
        1,
    ),
    ("linear_recurrence_nth linear_recurrence_nth_mod", "init", 3),
    ("linear_recurrence_nth", "work", 6),
    ("linear_recurrence_nth_mod", "p", 6),
    ("linear_recurrence_nth_mod", "work", 7),
];
fn expected_error(name: &str, error: &Error) -> (i32, &'static str) {
    match error {
        Error::InvalidInput { name: field, .. } => {
            let position = POSITIONS
                .iter()
                .find(|(names, f, _)| names.split_whitespace().any(|n| n == name) && f == field)
                .unwrap_or_else(|| panic!("{name}: unmapped core error name {field}"));
            (1 + 256 * position.2, field)
        }
        Error::Overflow { .. } => (2, ""),
        Error::NoValue { .. } => (3, ""),
        other => panic!("{name}: unmapped core error {other:?}"),
    }
}
#[rustfmt::skip]
fn detail() -> RmSequencesErrorDetail {
    RmSequencesErrorDetail { code: 99, set: 99, expected: 99, found: 99, index: 99,
        expected_value: 99.0, found_value: 99.0, field: [99; 32], reason: [99; 128] }
}
fn text(chars: &[c_char]) -> String {
    String::from_utf8(
        chars
            .iter()
            .take_while(|&&c| c != 0)
            .map(|c| c.to_ne_bytes()[0])
            .collect(),
    )
    .unwrap()
}
#[derive(Debug, PartialEq, Eq)]
struct Observation {
    code: i32,
    bits: Vec<u8>,
    field: String,
    /// The C output in the fixture text form (integer, `true`/`false`, `none`, `[a,b]`, `n;[a,b]`).
    shown: String,
    /// The largest magnitude the C output type holds.
    limit: u128,
}
fn list_text<T: ToString>(values: &[T]) -> String {
    let items: Vec<String> = values.iter().map(ToString::to_string).collect();
    format!("[{}]", items.join(","))
}
fn compare<T>(
    row: &Row<'_>,
    result: &Result<T, Error>,
    code: i32,
    d: &RmSequencesErrorDetail,
    expected: &[u8],
    actual: Vec<u8>,
    (shown, limit): (String, u128),
) -> (Observation, bool) {
    let (want_code, field) = result
        .as_ref()
        .err()
        .map_or((0, ""), |e| expected_error(row.name, e));
    let clean = d.set == 0
        && d.expected == 0
        && d.found == 0
        && d.index == 0
        && d.expected_value.to_bits() == 0
        && d.found_value.to_bits() == 0;
    let valid = code == want_code
        && d.code == want_code
        && text(&d.field) == field
        && d.field.contains(&0)
        && d.reason.contains(&0)
        && clean
        && actual == expected
        && (code != 0 || (d.field == [0; 32] && d.reason == [0; 128]));
    (
        Observation {
            code,
            bits: actual,
            field: text(&d.field),
            shown,
            limit,
        },
        valid,
    )
}
#[rustfmt::skip]
macro_rules! call {
    (membership, $r:ident, $f:expr, $c:path, $t:ty, [$($i:literal),*]) => {
        call!(option, $r, |x| Ok(($f)(x)), $c, $t, [$($i),*])
    };
    (sieve, $r:ident, $f:expr, $c:path, $t:ty, []) => {
        call!(prefix, $r, |out: &mut [u64]| { ($f)(out); Ok(()) }, $c, $t, [])
    };
    (scalar, $r:ident, $f:expr, $c:path, $t:ty, [$($i:literal),*]) => {{
        let result: Result<$t, Error> = ($f)($($r.arg($i)),*);
        let mut out: $t = 99;
        let mut d = detail();
        // SAFETY: Outputs are separate writable objects of the exported types.
        let code = unsafe { $c($($r.arg($i),)* &raw mut out, &raw mut d) };
        let expected = result.as_ref().copied().unwrap_or(99).to_ne_bytes().to_vec();
        compare($r, &result, code, &d, &expected, out.to_ne_bytes().to_vec(), (out.to_string(), limit::<$t>()))
    }};
    (boolean, $r:ident, $f:expr, $c:path, $t:ty, []) => {{
        let result: Result<i32, Error> = Ok(i32::from(($f)($r.arg(0))));
        let mut out = 99_i32;
        let mut d = detail();
        // SAFETY: Both outputs are separate writable objects.
        let code = unsafe { $c($r.arg(0), &raw mut out, &raw mut d) };
        compare($r, &result, code, &d, &result.as_ref().unwrap().to_ne_bytes().to_vec(), out.to_ne_bytes().to_vec(),
            ((if out == 0 { "false" } else { "true" }).to_string(), u128::MAX))
    }};
    (option, $r:ident, $f:expr, $c:path, $t:ty, [$($i:literal),*]) => {{
        let result: Result<Option<$t>, Error> = ($f)($($r.arg($i)),*);
        let (mut out, mut found): ($t, i32) = (99, 99);
        let mut d = detail();
        // SAFETY: Value, flag and detail each have independent writable storage.
        let code = unsafe { $c($($r.arg($i),)* &raw mut out, &raw mut found, &raw mut d) };
        let (want, flag) = result.as_ref().map_or((99, 99), |v| (v.unwrap_or_default(), i32::from(v.is_some())));
        compare($r, &result, code, &d, &[want.to_ne_bytes().as_slice(), &flag.to_ne_bytes()].concat(),
            [out.to_ne_bytes().as_slice(), &found.to_ne_bytes()].concat(),
            (if found == 1 { out.to_string() } else { "none".to_string() }, limit::<$t>()))
    }};
    (prefix, $r:ident, $f:expr, $c:path, $t:ty, []) => {{
        let mut expected = vec![99_u64; $r.arg(0)];
        let mut out = expected.clone();
        let result: Result<(), Error> = ($f)(&mut expected);
        let mut d = detail();
        // SAFETY: The vector covers its length, and detail is separate; empty pointers are non-null.
        let code = unsafe { $c(out.as_mut_ptr(), out.len(), &raw mut d) };
        compare($r, &result, code, &d, &bytes(&expected), bytes(&out), (list_text(&out), limit::<u64>()))
    }};
    (transform, $r:ident, $f:expr, $c:path, $t:ty, []) => {{
        let input: Vec<i128> = $r.list(0);
        let mut expected = vec![99_i128; $r.arg(1)];
        let mut out = expected.clone();
        let result = ($f)(&input, &mut expected);
        let mut d = detail();
        // SAFETY: Input, output and detail are separate and all lengths match their storage.
        let code = unsafe { $c(input.as_ptr(), input.len(), out.as_mut_ptr(), out.len(), &raw mut d) };
        compare($r, &result, code, &d, &bytes128(&expected), bytes128(&out), (list_text(&out), limit::<i128>()))
    }};
    (euler, $r:ident, $f:expr, $c:path, $t:ty, []) => {{
        let input: Vec<i128> = $r.list(0);
        let mut expected = vec![99_i128; $r.arg(1)];
        let mut out = expected.clone();
        let mut work = vec![0_i128; $r.arg(2)];
        let mut cwork = work.clone();
        let result = ($f)(&input, &mut expected, &mut work);
        let mut d = detail();
        // SAFETY: Each vector owns separate storage covering its stated length, as does detail.
        let code = unsafe { $c(input.as_ptr(), input.len(), out.as_mut_ptr(), out.len(), cwork.as_mut_ptr(), cwork.len(), &raw mut d) };
        compare($r, &result, code, &d, &bytes128(&expected), bytes128(&out), (list_text(&out), limit::<i128>()))
    }};
    (recurrence, $r:ident, $f:expr, $c:path, $t:ty, [$work_index:literal $(,$extra:literal)*]) => {{
        let coeffs: Vec<$t> = $r.list(0);
        let init: Vec<$t> = $r.list(1);
        let mut work = vec![<$t>::default(); $r.arg($work_index)];
        let mut cwork = work.clone();
        let result = ($f)(&coeffs, &init, $r.arg(2), $($r.arg($extra),)* &mut work);
        let mut out: $t = 99;
        let mut d = detail();
        // SAFETY: All slices and scalar outputs have separate storage with matching lengths.
        let code = unsafe { $c(coeffs.as_ptr(), coeffs.len(), init.as_ptr(), init.len(), $r.arg(2), $($r.arg($extra),)* cwork.as_mut_ptr(), cwork.len(), &raw mut out, &raw mut d) };
        compare($r, &result, code, &d, &result.as_ref().copied().unwrap_or(99).to_ne_bytes().to_vec(), out.to_ne_bytes().to_vec(),
            (out.to_string(), limit::<$t>()))
    }};
    (massey, $r:ident, $f:expr, $c:path, $t:ty, []) => {{
        let seq: Vec<u64> = $r.list(0);
        let mut expected = vec![99_u64; $r.arg(2)];
        let mut out = expected.clone();
        let mut work = vec![0_u64; $r.arg(3)];
        let mut cwork = work.clone();
        let result = ($f)(&seq, $r.arg(1), &mut expected, &mut work);
        let mut written = 99_usize;
        let mut d = detail();
        // SAFETY: All buffers, written and detail own disjoint storage of the stated sizes.
        let code = unsafe { $c(seq.as_ptr(), seq.len(), $r.arg(1), out.as_mut_ptr(), out.len(), cwork.as_mut_ptr(), cwork.len(), &raw mut written, &raw mut d) };
        let mut want = bytes(&expected);
        want.extend(result.as_ref().copied().unwrap_or(99).to_ne_bytes());
        let mut got = bytes(&out);
        got.extend(written.to_ne_bytes());
        let shown = format!("{written};{}", list_text(&out[..written.min(out.len())]));
        compare($r, &result, code, &d, &want, got, (shown, limit::<u64>()))
    }};
    (guess, $r:ident, $f:expr, $c:path, $t:ty, []) => {{
        let seq: Vec<i128> = $r.list(0);
        let mut expected = vec![99_i128; $r.arg(1)];
        let mut out = expected.clone();
        let mut work = vec![0_u64; $r.arg(2)];
        let mut cwork = work.clone();
        let result = ($f)(&seq, &mut expected, &mut work);
        let (mut written, mut found) = (99_usize, 99_i32);
        let mut d = detail();
        // SAFETY: Each slice and scalar output has separate storage covering its declared size.
        let code = unsafe { $c(seq.as_ptr(), seq.len(), out.as_mut_ptr(), out.len(), cwork.as_mut_ptr(), cwork.len(), &raw mut written, &raw mut found, &raw mut d) };
        let (length, flag) = result.as_ref().map_or((99, 99_i32), |v| (v.unwrap_or_default(), i32::from(v.is_some())));
        let mut want = bytes128(&expected);
        want.extend(length.to_ne_bytes()); want.extend(flag.to_ne_bytes());
        let mut got = bytes128(&out);
        got.extend(written.to_ne_bytes()); got.extend(found.to_ne_bytes());
        let shown = if found == 1 { format!("{written};{}", list_text(&out[..written.min(out.len())])) } else { "none".to_string() };
        compare($r, &result, code, &d, &want, got, (shown, limit::<i128>()))
    }};
}
/// The largest magnitude of the integer type `T` (from its `MAX`).
fn limit<T: TryInto<u128> + Bounded>() -> u128 {
    T::MAX.try_into().unwrap_or(u128::MAX)
}
trait Bounded: Sized {
    const MAX: Self;
}
macro_rules! bounded {
    ($($t:ty),*) => {$(impl Bounded for $t { const MAX: Self = <$t>::MAX; })*};
}
bounded!(i8, u32, u64, i128);
fn bytes(values: &[u64]) -> Vec<u8> {
    values.iter().flat_map(|v| v.to_ne_bytes()).collect()
}
fn bytes128(values: &[i128]) -> Vec<u8> {
    values.iter().flat_map(|v| v.to_ne_bytes()).collect()
}
macro_rules! functions {
    ($($name:ident: $kind:ident, $core:path, $c:path, $t:ty, [$($i:literal),*];)*) => {
        fn run(row: &Row<'_>) -> Option<(Observation, bool)> {
            match row.name {
                $(stringify!($name) => Some(call!($kind, row, $core, $c, $t, [$($i),*])),)*
                _ => None,
            }
        }
    };
}
#[rustfmt::skip]
functions! {
    totient: scalar, core_api::totient, c_api::rm_sequences_totient, u64, [0];
    mobius: scalar, core_api::mobius, c_api::rm_sequences_mobius, i8, [0];
    divisor_count: scalar, core_api::divisor_count, c_api::rm_sequences_divisor_count, u64, [0];
    divisor_sigma: scalar, core_api::divisor_sigma, c_api::rm_sequences_divisor_sigma, u64, [0,1];
    omega: scalar, core_api::omega, c_api::rm_sequences_omega, u32, [0];
    big_omega: scalar, core_api::big_omega, c_api::rm_sequences_big_omega, u32, [0];
    binomial: scalar, core_api::binomial, c_api::rm_sequences_binomial, u64, [0,1];
    catalan: scalar, core_api::catalan, c_api::rm_sequences_catalan, u64, [0];
    bell: scalar, core_api::bell, c_api::rm_sequences_bell, u64, [0];
    stirling2: scalar, core_api::stirling2, c_api::rm_sequences_stirling2, u64, [0,1];
    stirling1: scalar, core_api::stirling1, c_api::rm_sequences_stirling1, u64, [0,1];
    factorial: scalar, core_api::factorial, c_api::rm_sequences_factorial, u64, [0];
    double_factorial: scalar, core_api::double_factorial, c_api::rm_sequences_double_factorial, u64, [0];
    subfactorial: scalar, core_api::subfactorial, c_api::rm_sequences_subfactorial, u64, [0];
    polygonal: scalar, core_api::polygonal, c_api::rm_sequences_polygonal, u64, [0,1];
    pyramidal: scalar, core_api::pyramidal, c_api::rm_sequences_pyramidal, u64, [0,1];
    polygonal_index: option, core_api::polygonal_index, c_api::rm_sequences_polygonal_index, u64, [0,1];
    fibonacci: scalar, core_api::fibonacci, c_api::rm_sequences_fibonacci, u64, [0];
    lucas: scalar, core_api::lucas, c_api::rm_sequences_lucas, u64, [0];
    fibonacci_index: membership, core_api::fibonacci_index, c_api::rm_sequences_fibonacci_index, u32, [0];
    fibonacci_into: prefix, core_api::fibonacci_into, c_api::rm_sequences_fibonacci_into, u64, [];
    partitions_into: prefix, core_api::partitions_into, c_api::rm_sequences_partitions_into, u64, [];
    distinct_partitions_into: prefix, core_api::distinct_partitions_into, c_api::rm_sequences_distinct_partitions_into, u64, [];
    primes_into: sieve, core_api::primes_into, c_api::rm_sequences_primes_into, u64, [];
    is_prime: boolean, core_api::is_prime, c_api::rm_sequences_is_prime, i32, [];
    next_prime: scalar, core_api::next_prime, c_api::rm_sequences_next_prime, u64, [0];
    prev_prime: scalar, core_api::prev_prime, c_api::rm_sequences_prev_prime, u64, [0];
    nth_prime: scalar, core_api::nth_prime, c_api::rm_sequences_nth_prime, u64, [0];
    binomial_transform: transform, core_api::binomial_transform, c_api::rm_sequences_binomial_transform, i128, [];
    inverse_binomial_transform: transform, core_api::inverse_binomial_transform, c_api::rm_sequences_inverse_binomial_transform, i128, [];
    mobius_transform: transform, core_api::mobius_transform, c_api::rm_sequences_mobius_transform, i128, [];
    inverse_mobius_transform: transform, core_api::inverse_mobius_transform, c_api::rm_sequences_inverse_mobius_transform, i128, [];
    euler_transform: euler, core_api::euler_transform, c_api::rm_sequences_euler_transform, i128, [];
    inverse_euler_transform: euler, core_api::inverse_euler_transform, c_api::rm_sequences_inverse_euler_transform, i128, [];
    linear_recurrence_nth: recurrence, core_api::linear_recurrence_nth, c_api::rm_sequences_linear_recurrence_nth, i128, [3];
    linear_recurrence_nth_mod: recurrence, core_api::linear_recurrence_nth_mod, c_api::rm_sequences_linear_recurrence_nth_mod, u64, [4,3];
    berlekamp_massey: massey, core_api::berlekamp_massey, c_api::rm_sequences_berlekamp_massey, u64, [];
    guess_linear_recurrence: guess, core_api::guess_linear_recurrence, c_api::rm_sequences_guess_linear_recurrence, i128, [];
}
#[test]
fn fixture_replay() {
    let (mut used, mut skipped) = (0, 0);
    let mut differences = Vec::new();
    for row in rows() {
        if let Some((observation, valid)) = run(&row) {
            used += 1;
            if !valid {
                differences.push(format!(
                    "{}({}): code {}, field {:?}, bits differ or detail invalid",
                    row.name,
                    row.args.join(";"),
                    observation.code,
                    observation.field
                ));
            }
        } else {
            skipped += 1;
        }
    }
    println!("fixture rows: replayed {used}, skipped {skipped}");
    assert!(used > 0);
    assert!(
        differences.is_empty(),
        "{} failed rows:\n{}",
        differences.len(),
        differences
            .into_iter()
            .take(19)
            .collect::<Vec<_>>()
            .join("\n")
    );
}
#[test]
fn four_threads_match_serial() {
    let cases: Vec<_> = rows()
        .into_iter()
        .filter(|r| {
            matches!(
                r.name,
                "totient" | "fibonacci" | "polygonal_index" | "euler_transform"
            )
        })
        .collect();
    let serial: Vec<_> = cases
        .iter()
        .map(|r| {
            let (o, valid) = run(r).unwrap();
            assert!(valid, "{}", r.name);
            o
        })
        .collect();
    std::thread::scope(|scope| {
        let mut handles = Vec::new();
        for start in 0..4 {
            let (cases, serial) = (&cases, &serial);
            handles.push(scope.spawn(move || {
                for repeat in 0..3 {
                    for offset in 0..cases.len() {
                        let index = (start + repeat + offset) % cases.len();
                        let (o, valid) = run(&cases[index]).unwrap();
                        assert!(valid, "{}", cases[index].name);
                        assert_eq!(o, serial[index], "{}", cases[index].name);
                    }
                }
            }));
        }
        for handle in handles {
            handle.join().unwrap();
        }
    });
    println!("thread rows: {}, threads: 4, repeats: 3", cases.len());
}
type CScalar = unsafe extern "C" fn(u32, *mut u64, *mut RmSequencesErrorDetail) -> i32;
/// Finds the first Overflow of `core`, then checks the C function at the two sides of it.
fn c_limit(rust_fn: fn(u32) -> Result<u64, Error>, c: CScalar) -> u32 {
    let first = (0_u32..2000)
        .find(|&n| matches!(rust_fn(n), Err(Error::Overflow { .. })))
        .expect("an overflow limit exists");
    assert!(first > 0);
    for (n, want) in [
        (first - 1, (0, rust_fn(first - 1).unwrap(), 0)),
        (first, (2, 99, 2)),
    ] {
        let mut out = 99_u64;
        let mut d = detail();
        // SAFETY: Outputs are separate writable objects of the exported types.
        let status = unsafe { c(n, &raw mut out, &raw mut d) };
        assert_eq!((status, out, d.code), want, "n = {n}");
    }
    first
}
/// D3.1, D3.5, D3.9: the u64 Overflow limit through the C surface equals the Rust limit.
#[test]
fn c_overflow_limits_equal_rust_limits() {
    assert_eq!(
        c_limit(core_api::fibonacci, c_api::rm_sequences_fibonacci),
        94
    );
    c_limit(core_api::lucas, c_api::rm_sequences_lucas);
    c_limit(core_api::catalan, c_api::rm_sequences_catalan);
    c_limit(core_api::bell, c_api::rm_sequences_bell);
    c_limit(core_api::factorial, c_api::rm_sequences_factorial);
    c_limit(
        core_api::double_factorial,
        c_api::rm_sequences_double_factorial,
    );
    c_limit(core_api::subfactorial, c_api::rm_sequences_subfactorial);
}
/// D3.10: the u64 prefix length limit of both partition tables equals the Rust limit.
#[test]
fn c_partition_limits_equal_rust_limits() {
    macro_rules! limit {
        ($core:expr, $c:path) => {{
            let fits = |len: usize| {
                let mut out = vec![0_u64; len];
                let mut d = detail();
                // SAFETY: `out` holds `len` writable entries and `d` is writable.
                let code = unsafe { $c(out.as_mut_ptr(), len, &raw mut d) };
                (code, ($core)(&mut vec![0_u64; len]).is_ok())
            };
            let first = (0_usize..4000).find(|&len| !fits(len).1).unwrap();
            assert_eq!(fits(first - 1), (0, true));
            assert_eq!(fits(first), (2, false));
            first
        }};
    }
    assert!(
        limit!(
            core_api::partitions_into::<u64>,
            c_api::rm_sequences_partitions_into
        ) > 400
    );
    assert!(
        limit!(
            core_api::distinct_partitions_into::<u64>,
            c_api::rm_sequences_distinct_partitions_into
        ) > 700
    );
}
/// D5: every exported function has fixture rows; the error kinds 1 to 4 are reached by calls.
#[test]
fn every_function_has_rows_and_kinds_one_to_four_are_reached() {
    let called = rows()
        .iter()
        .filter(|r| run(r).is_some())
        .map(|r| r.name)
        .collect::<std::collections::BTreeSet<_>>();
    assert_eq!(
        called.len(),
        38,
        "functions replayed from fixture rows: {called:?}"
    );
    let mut kinds = std::collections::BTreeSet::new();
    for row in rows() {
        if let Some((o, _)) = run(&row) {
            kinds.insert(o.code & 0xff);
        }
    }
    let mut d = detail();
    // SAFETY: a null output is the case under test; `d` is writable.
    let null_code = unsafe { c_api::rm_sequences_totient(1, core::ptr::null_mut(), &raw mut d) };
    kinds.insert(null_code & 0xff);
    for kind in 1..=4 {
        assert!(
            kinds.contains(&kind),
            "status {kind} not reached: {kinds:?}"
        );
    }
}
/// D5: statuses 5 (panic) and 6 (unknown error) cannot be reached by a valid public call.
/// The gap is named here; the test checks that both kinds decode and carry a name.
#[test]
fn statuses_five_and_six_are_named_gaps() {
    for kind in [5, 6] {
        assert_eq!(c_api::rm_sequences_error_kind(kind), kind);
        let name = c_api::rm_sequences_error_kind_name(kind);
        assert!(!name.is_null());
    }
}
/// The rows of `tests/sverif/generated/fresh_points.tsv` (made by `tools/sverif/fresh_points.py`).
fn fresh_rows() -> Vec<(Row<'static>, [&'static str; 3])> {
    let text = include_str!("../../tests/sverif/generated/fresh_points.tsv");
    let mut lines = text.lines().filter(|l| !l.starts_with('#'));
    assert_eq!(lines.next(), Some("function\targs\terror\to\tx"));
    lines
        .map(|line| {
            let cells: Vec<_> = line.split('\t').collect();
            assert_eq!(cells.len(), 5, "bad row {line:?}");
            let row = Row {
                name: cells[0],
                args: cells[1].split(';').collect(),
            };
            (row, [cells[2], cells[3], cells[4]])
        })
        .collect()
}
/// True when an integer of `text` has a magnitude above `limit`.
fn above(text: &str, limit: u128) -> bool {
    text.split(|ch: char| !ch.is_ascii_digit())
        .filter(|s| !s.is_empty())
        .any(|s| s.parse::<u128>().map_or(true, |v| v > limit))
}
/// D5.7: each fresh oracle row through the C functions equals the O column (and X when given),
/// or the error kind: the `error` column, or Overflow when O does not fit the C output type.
/// A row whose argument does not fit the C parameter type (above u64) cannot be called.
#[test]
fn fresh_points_through_c_equal_oracle() {
    let (mut values, mut errors, mut unrepresentable) = (0, 0, Vec::new());
    let mut names = std::collections::BTreeSet::new();
    let mut differences = Vec::new();
    for (row, [error, o, x]) in fresh_rows() {
        let at = format!("{}({}) error={error} o={o}", row.name, row.args.join(";"));
        if above(&row.args.join(";"), u128::from(u64::MAX)) {
            unrepresentable.push(at);
            continue;
        }
        let (obs, valid) = run(&row).unwrap_or_else(|| panic!("{at}: no C function"));
        names.insert(row.name);
        if !valid {
            differences.push(format!("{at}: C differs from core (code {})", obs.code));
        }
        let want_code = match error {
            "-" if above(o, obs.limit) => 2,
            "-" => 0,
            "Overflow" => 2,
            "NoValue" => 3,
            kind => {
                let field = kind
                    .strip_prefix("InvalidInput:")
                    .unwrap_or_else(|| panic!("{at}: kind"));
                if obs.field != field {
                    differences.push(format!("{at}: field {:?}", obs.field));
                }
                1
            }
        };
        if obs.code & 0xff != want_code {
            differences.push(format!("{at}: C status {} want {want_code}", obs.code));
        } else if want_code == 0 {
            values += 1;
            if obs.shown != o || (x != "-" && obs.shown != x) {
                differences.push(format!("{at}: C gives {}", obs.shown));
            }
        } else {
            errors += 1;
        }
    }
    println!(
        "fresh rows through C: {values} values, {errors} errors, {} not callable: {unrepresentable:?}",
        unrepresentable.len()
    );
    assert!(differences.is_empty(), "{}", differences.join("\n"));
    assert_eq!(names.len(), 38, "functions with a fresh C row: {names:?}");
    assert!(values > 0 && errors > 0);
    // Only fibonacci_index takes an argument above u64 in the fresh file; its C parameter is u64.
    assert!(
        unrepresentable
            .iter()
            .all(|r| r.starts_with("fibonacci_index(")),
        "{unrepresentable:?}"
    );
    assert!(unrepresentable.len() <= 3, "{unrepresentable:?}");
}
/// The functions of the C header that end with a detail pointer: name and parameter names.
fn header_functions() -> Vec<(String, Vec<String>)> {
    include_str!("../include/ricemath_sequences.h")
        .lines()
        .filter_map(|line| line.strip_prefix("int32_t rm_sequences_"))
        .filter_map(|rest| {
            let (name, params) = rest.split_once('(')?;
            let params = params.split_once(')')?.0;
            let names: Vec<String> = params
                .split(',')
                .map(|p| p.trim().rsplit([' ', '*']).next().unwrap().to_owned())
                .collect();
            (names.last().map(String::as_str) == Some("detail")).then(|| (name.to_owned(), names))
        })
        .collect()
}
/// The one-based positions of the pointer parameters (without detail) of a header function.
fn header_pointer_positions(name: &str) -> Vec<usize> {
    let line = include_str!("../include/ricemath_sequences.h")
        .lines()
        .find(|l| l.starts_with(&format!("int32_t rm_sequences_{name}(")))
        .unwrap();
    let params = line.split_once('(').unwrap().1.split_once(')').unwrap().0;
    params
        .split(',')
        .enumerate()
        .filter(|(_, p)| p.contains('*') && !p.contains("detail"))
        .map(|(i, _)| i + 1)
        .collect()
}
/// The 38 function names of the `pub use` lines of the core `src/lib.rs`.
fn rust_names() -> Vec<String> {
    let lib = include_str!("../../src/lib.rs");
    let start = lib.find("pub use uint::Uint;").unwrap();
    let end = lib.find("/// The crate version").unwrap();
    lib[start..end]
        .split("pub use")
        .skip(2)
        .flat_map(|item| {
            let (_, names) = item.split_once("::").unwrap();
            names
                .replace(['{', '}', ';'], " ")
                .split(',')
                .map(|n| n.trim().to_owned())
                .filter(|n| !n.is_empty())
                .collect::<Vec<_>>()
        })
        // The factor module is not in the C interface yet: a later task adds it.
        .filter(|n| !FACTOR_NAMES.contains(&n.as_str()))
        .collect()
}
/// Rust exports of `factor.rs` that have no C function yet.
const FACTOR_NAMES: [&str; 5] = [
    "abc_quality",
    "factor",
    "factor_u128",
    "is_prime_u128",
    "radical",
];
/// The named numbers and the prime count: public in the core modules, not at the crate root, with
/// a `_u128` export next to the four unsigned ones.
const MODULE_NAMES: [&str; 18] = [
    "abc_quality",
    "factor",
    "factor_u128",
    "is_prime_u128",
    "radical",
    "motzkin",
    "motzkin_u128",
    "schroeder_large",
    "schroeder_large_u128",
    "schroeder_small",
    "schroeder_small_u128",
    "zigzag",
    "zigzag_u128",
    "zigzag_work_len",
    "bernoulli",
    "genocchi",
    "prime_count",
    "prime_count_work_len",
];
/// D5.1: the header function names equal the 38 Rust names and the 18 module names.
#[test]
fn header_names_equal_rust_names() {
    let mut header: Vec<String> = header_functions().into_iter().map(|(n, _)| n).collect();
    let mut rust = rust_names();
    assert_eq!(rust.len(), 38, "{rust:?}");
    rust.extend(MODULE_NAMES.map(str::to_owned));
    assert_eq!(header.len(), 56, "{header:?}");
    header.sort();
    rust.sort();
    assert_eq!(header, rust);
}
/// D5.21 (C part): the C argument names, without `_len` lengths and the detail pointer, are the
/// spec signature names in the Rust order, then only the C outputs `out`, `found`, `written`.
#[test]
fn c_argument_order_equals_spec_signatures() {
    let specs = [
        include_str!("../../spec/arithmetic.yaml"),
        include_str!("../../spec/berlekamp_massey.yaml"),
        include_str!("../../spec/combinatorial.yaml"),
        include_str!("../../spec/elementary.yaml"),
        include_str!("../../spec/euler_transform.yaml"),
        include_str!("../../spec/fibonacci.yaml"),
        include_str!("../../spec/guess.yaml"),
        include_str!("../../spec/linear_recurrence.yaml"),
        include_str!("../../spec/named_numbers.yaml"),
        include_str!("../../spec/partitions.yaml"),
        include_str!("../../spec/prime_count.yaml"),
        include_str!("../../spec/primes.yaml"),
        include_str!("../../spec/transform.yaml"),
    ];
    let mut signatures = std::collections::BTreeMap::new();
    for line in specs.iter().flat_map(|s| s.lines()) {
        let Some(rest) = line.trim().strip_prefix("pub fn ") else {
            continue;
        };
        let name = rest.split(['<', '(']).next().unwrap().to_owned();
        let params = rest.split_once('(').unwrap().1.split_once(')').unwrap().0;
        let names: Vec<String> = params
            .split(',')
            .filter(|p| !p.trim().is_empty())
            .map(|p| p.split(':').next().unwrap().trim().to_owned())
            .collect();
        signatures.insert(name, names);
    }
    assert_eq!(signatures.len(), 47);
    for (name, c_params) in header_functions() {
        // The factor module has no spec file (spec/ is not changed here); capi/tests/factor.rs
        // covers its five exports.
        if FACTOR_NAMES.contains(&name.strip_prefix("rm_sequences_").unwrap_or(&name)) {
            continue;
        }
        let rust = signatures
            .get(name.strip_suffix("_u128").unwrap_or(&name))
            .unwrap_or_else(|| panic!("{name}: no spec"));
        let c: Vec<&String> = c_params
            .iter()
            .filter(|p| !p.ends_with("_len") && *p != "detail")
            .collect();
        let (head, tail) = c.split_at(rust.len().min(c.len()));
        assert_eq!(
            head.iter().map(|s| s.as_str()).collect::<Vec<_>>(),
            rust.iter().map(String::as_str).collect::<Vec<_>>(),
            "{name}: C order {c:?}"
        );
        for extra in tail {
            assert!(
                ["out", "found", "written", "numerator", "denominator"].contains(&extra.as_str()),
                "{name}: extra C argument {extra}"
            );
        }
    }
}
type Call = fn(&dyn Fn(usize) -> *mut u128, *mut RmSequencesErrorDetail) -> i32;
/// Each C function, called with the pointer of each one-based position from `p`.
#[rustfmt::skip]
fn pointer_calls() -> Vec<(&'static str, Call)> {
    macro_rules! c {
        ($e:expr) => {
            // SAFETY: `p` gives null or a distinct, aligned, writable buffer of 16 `u128` for
            // each position; every length is at most 16 elements of at most 16 bytes.
            unsafe { $e }
        };
    }
    {
        vec![
            ("totient", |p, d| c!(c_api::rm_sequences_totient(5, p(2).cast(), d))),
            ("mobius", |p, d| c!(c_api::rm_sequences_mobius(5, p(2).cast(), d))),
            ("divisor_count", |p, d| c!(c_api::rm_sequences_divisor_count(5, p(2).cast(), d))),
            ("divisor_sigma", |p, d| c!(c_api::rm_sequences_divisor_sigma(1, 5, p(3).cast(), d))),
            ("omega", |p, d| c!(c_api::rm_sequences_omega(5, p(2).cast(), d))),
            ("big_omega", |p, d| c!(c_api::rm_sequences_big_omega(5, p(2).cast(), d))),
            ("binomial", |p, d| c!(c_api::rm_sequences_binomial(5, 2, p(3).cast(), d))),
            ("catalan", |p, d| c!(c_api::rm_sequences_catalan(5, p(2).cast(), d))),
            ("bell", |p, d| c!(c_api::rm_sequences_bell(5, p(2).cast(), d))),
            ("stirling2", |p, d| c!(c_api::rm_sequences_stirling2(5, 2, p(3).cast(), d))),
            ("stirling1", |p, d| c!(c_api::rm_sequences_stirling1(5, 2, p(3).cast(), d))),
            ("berlekamp_massey", |p, d| c!(c_api::rm_sequences_berlekamp_massey(
                p(1).cast_const().cast(), 4, 7, p(4).cast(), 4, p(6).cast(), 16, p(8).cast(), d))),
            ("factorial", |p, d| c!(c_api::rm_sequences_factorial(5, p(2).cast(), d))),
            ("double_factorial", |p, d| c!(c_api::rm_sequences_double_factorial(5, p(2).cast(), d))),
            ("subfactorial", |p, d| c!(c_api::rm_sequences_subfactorial(5, p(2).cast(), d))),
            ("polygonal", |p, d| c!(c_api::rm_sequences_polygonal(5, 3, p(3).cast(), d))),
            ("pyramidal", |p, d| c!(c_api::rm_sequences_pyramidal(5, 3, p(3).cast(), d))),
            ("polygonal_index", |p, d| c!(c_api::rm_sequences_polygonal_index(
                5, 12, p(3).cast(), p(4).cast(), d))),
            ("euler_transform", |p, d| c!(c_api::rm_sequences_euler_transform(
                p(1).cast_const().cast(), 4, p(3).cast(), 4, p(5).cast(), 16, d))),
            ("inverse_euler_transform", |p, d| c!(c_api::rm_sequences_inverse_euler_transform(
                p(1).cast_const().cast(), 4, p(3).cast(), 4, p(5).cast(), 16, d))),
            ("fibonacci", |p, d| c!(c_api::rm_sequences_fibonacci(5, p(2).cast(), d))),
            ("lucas", |p, d| c!(c_api::rm_sequences_lucas(5, p(2).cast(), d))),
            ("fibonacci_into", |p, d| c!(c_api::rm_sequences_fibonacci_into(p(1).cast(), 4, d))),
            ("fibonacci_index", |p, d| c!(c_api::rm_sequences_fibonacci_index(
                5, p(2).cast(), p(3).cast(), d))),
            ("guess_linear_recurrence", |p, d| c!(c_api::rm_sequences_guess_linear_recurrence(
                p(1).cast_const().cast(), 4, p(3).cast(), 4, p(5).cast(), 16, p(7).cast(),
                p(8).cast(), d))),
            ("linear_recurrence_nth", |p, d| c!(c_api::rm_sequences_linear_recurrence_nth(
                p(1).cast_const().cast(), 2, p(3).cast_const().cast(), 2, 5, p(6).cast(), 16,
                p(8).cast(), d))),
            ("linear_recurrence_nth_mod", |p, d| c!(c_api::rm_sequences_linear_recurrence_nth_mod(
                p(1).cast_const().cast(), 2, p(3).cast_const().cast(), 2, 5, 7, p(7).cast(), 16,
                p(9).cast(), d))),
            ("partitions_into", |p, d| c!(c_api::rm_sequences_partitions_into(p(1).cast(), 4, d))),
            ("distinct_partitions_into", |p, d| c!(c_api::rm_sequences_distinct_partitions_into(
                p(1).cast(), 4, d))),
            ("primes_into", |p, d| c!(c_api::rm_sequences_primes_into(p(1).cast(), 4, d))),
            ("is_prime", |p, d| c!(c_api::rm_sequences_is_prime(5, p(2).cast(), d))),
            ("next_prime", |p, d| c!(c_api::rm_sequences_next_prime(5, p(2).cast(), d))),
            ("prev_prime", |p, d| c!(c_api::rm_sequences_prev_prime(5, p(2).cast(), d))),
            ("nth_prime", |p, d| c!(c_api::rm_sequences_nth_prime(5, p(2).cast(), d))),
            ("binomial_transform", |p, d| c!(c_api::rm_sequences_binomial_transform(
                p(1).cast_const().cast(), 4, p(3).cast(), 4, d))),
            ("inverse_binomial_transform", |p, d| c!(c_api::rm_sequences_inverse_binomial_transform(
                p(1).cast_const().cast(), 4, p(3).cast(), 4, d))),
            ("mobius_transform", |p, d| c!(c_api::rm_sequences_mobius_transform(
                p(1).cast_const().cast(), 4, p(3).cast(), 4, d))),
            ("inverse_mobius_transform", |p, d| c!(c_api::rm_sequences_inverse_mobius_transform(
                p(1).cast_const().cast(), 4, p(3).cast(), 4, d))),
        ]
    }
}
/// D5.3: a null at each pointer position of each C function returns `NULL_POINTER` (4) plus 256
/// times that one-based position, fills detail with the code and the parameter name, and does
/// not crash; with every pointer valid, no call returns `NULL_POINTER`, `PANIC` or `UNKNOWN_ERROR`,
/// and a null detail pointer is accepted.
#[test]
fn every_null_pointer_position_returns_null_pointer_status() {
    let calls = pointer_calls();
    assert_eq!(calls.len(), 38);
    let header: std::collections::BTreeMap<String, Vec<String>> =
        header_functions().into_iter().collect();
    let mut buffers = [[0u128; 16]; 10];
    let base: Vec<*mut u128> = buffers.iter_mut().map(|b| b.as_mut_ptr()).collect();
    let mut checked = 0;
    for (name, call) in calls {
        let positions = header_pointer_positions(name);
        assert!(!positions.is_empty(), "{name}: no pointer");
        for &null_at in &positions {
            let p = |pos: usize| {
                assert!(
                    positions.contains(&pos),
                    "{name}: position {pos} is not a pointer"
                );
                if pos == null_at {
                    core::ptr::null_mut()
                } else {
                    base[pos]
                }
            };
            let mut d = detail();
            let code = call(&p, &raw mut d);
            let expected = 4 + 256 * i32::try_from(null_at).unwrap();
            assert_eq!(code, expected, "{name}: null at {null_at}");
            assert_eq!(d.code, code);
            assert_eq!(text(&d.field), header[name][null_at - 1], "{name}: field");
            assert_eq!(code, call(&p, core::ptr::null_mut()), "{name}: null detail");
            checked += 1;
        }
        let valid = |pos: usize| base[pos];
        let mut d = detail();
        let code = call(&valid, &raw mut d);
        assert!(
            !(4..=6).contains(&(code & 0xff)),
            "{name}: valid call gave {code}"
        );
        assert_eq!(d.code, code);
        assert_eq!(
            code,
            call(&valid, core::ptr::null_mut()),
            "{name}: null detail"
        );
    }
    assert!(checked >= 60, "pointer positions checked: {checked}");
}
/// D5.2: the three core variants map to 1, 2 and 3; no fixture call reaches 5 or 6.
#[test]
fn core_variants_map_and_no_replay_reaches_five_or_six() {
    let params: &[&[&str]] = &[&["n"]];
    let invalid = Error::InvalidInput {
        name: "n",
        reason: "r",
    };
    assert_eq!(c_api::error_code(&invalid, params), 1 + 256);
    assert_eq!(
        c_api::error_code(&Error::Overflow { reason: "r" }, params),
        2
    );
    assert_eq!(
        c_api::error_code(&Error::NoValue { reason: "r" }, params),
        3
    );
    let names = [
        "ok",
        "invalid_input",
        "overflow",
        "no_value",
        "null_pointer",
        "panic",
        "unknown_error",
    ];
    for (kind, name) in (0..).zip(names) {
        // SAFETY: the function returns a static zero-terminated string.
        let got = unsafe { core::ffi::CStr::from_ptr(c_api::rm_sequences_error_kind_name(kind)) };
        assert_eq!(got.to_str().unwrap(), name);
    }
    for row in rows() {
        if let Some((o, _)) = run(&row) {
            assert!(
                !(5..=6).contains(&(o.code & 0xff)),
                "{}: {}",
                row.name,
                o.code
            );
        }
    }
}
/// D5.4: the detail of `InvalidInput` and `Overflow` carries the code, the field and a reason; the
/// numeric fields stay unset (`set` is 0) because no core variant has a numeric field.
#[test]
fn detail_for_invalid_input_and_overflow() {
    let mut d = detail();
    let mut out = 0u64;
    // SAFETY: `out` and `d` are writable.
    let code = unsafe { c_api::rm_sequences_totient(0, &raw mut out, &raw mut d) };
    assert!(matches!(
        core_api::totient(0),
        Err(Error::InvalidInput { name: "n", .. })
    ));
    assert_eq!((code, d.code, d.set), (1 + 256, code, 0));
    assert_eq!(text(&d.field), "n");
    assert_ne!(text(&d.reason), "");
    let mut d = detail();
    // SAFETY: `out` and `d` are writable.
    let code = unsafe { c_api::rm_sequences_factorial(100, &raw mut out, &raw mut d) };
    assert!(matches!(
        core_api::factorial::<u64>(100),
        Err(Error::Overflow { .. })
    ));
    assert_eq!((code, d.code, d.set), (2, 2, 0));
    assert_eq!(text(&d.field), "");
    assert_ne!(text(&d.reason), "");
    assert_eq!((d.expected, d.found, d.index), (0, 0, 0));
}
/// D5.5: 128-bit values cross the C boundary exactly at 0, 1, 2^64, 2^127 - 1 and -2^127.
#[test]
fn wide_integers_round_trip() {
    for v in [0i128, 1, 1 << 64, i128::MAX, i128::MIN] {
        let a = [v];
        let mut out = [7i128];
        let mut d = detail();
        // SAFETY: `a` and `out` hold one element each and do not overlap; `d` is writable.
        let code = unsafe {
            c_api::rm_sequences_binomial_transform(a.as_ptr(), 1, out.as_mut_ptr(), 1, &raw mut d)
        };
        let mut want = [0i128];
        core_api::binomial_transform(&a, &mut want).unwrap();
        assert_eq!((code, out), (0, want), "{v}");
        assert_eq!(out, [v]);
    }
    for x in [
        0u128,
        1,
        1 << 64,
        i128::MAX.unsigned_abs(),
        u128::MAX,
        u128::from(core_api::fibonacci::<u64>(90).unwrap()),
    ] {
        let (mut out, mut found) = (99u32, 99i32);
        let mut d = detail();
        // SAFETY: `out`, `found` and `d` are writable.
        let code = unsafe {
            c_api::rm_sequences_fibonacci_index(x, &raw mut out, &raw mut found, &raw mut d)
        };
        assert_eq!(code, 0);
        let want = core_api::fibonacci_index(x);
        assert_eq!((found == 1).then_some(out), want, "{x}");
    }
}
