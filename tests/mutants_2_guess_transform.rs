//! Boundary tests for mutants of Berlekamp-Massey and the integer recurrence guesser.
use ricemath_sequences::berlekamp_massey::berlekamp_massey;
use ricemath_sequences::guess::guess_linear_recurrence;

fn bm(seq: &[u64], p: u64) -> (usize, Vec<u64>) {
    let mut out = vec![9_u64; seq.len()];
    let mut work = vec![0_u64; 2 * (seq.len() + 1)];
    let len = berlekamp_massey(seq, p, &mut out, &mut work).unwrap();
    (len, out)
}

#[test]
fn bm_length_equal_to_input_size() {
    // A single nonzero term after zeros needs a recurrence as long as the input.
    let (len, out) = bm(&[0, 0, 0, 1], 7);
    assert_eq!(len, 4);
    assert_eq!(out.len(), 4);
    let (len, out) = bm(&[0, 0, 0, 0, 0, 3], 11);
    assert_eq!(len, 6);
    assert_eq!(out.len(), 6);
    let (len, out) = bm(&[1], 5);
    assert_eq!(len, 1);
    assert_eq!(out.len(), 1);
}

#[test]
fn bm_fibonacci_mod_prime() {
    let (len, out) = bm(&[1, 1, 2, 3, 5, 8, 13, 21], 101);
    assert_eq!(len, 2);
    assert_eq!(&out[..2], &[1, 1]);
}

fn generate(coefficients: &[i128], start: &[i128], total: usize) -> Vec<i128> {
    let mut seq = start.to_vec();
    while seq.len() < total {
        let n = seq.len();
        let next: i128 = coefficients
            .iter()
            .enumerate()
            .map(|(j, c)| c * seq[n - j - 1])
            .sum();
        seq.push(next);
    }
    seq
}

fn guess(seq: &[i128]) -> Option<Vec<i128>> {
    let mut out = vec![0_i128; seq.len()];
    let mut work = vec![0_u64; 5 * seq.len() + 2];
    let len = guess_linear_recurrence(seq, &mut out, &mut work).unwrap()?;
    out.truncate(len);
    Some(out)
}

#[test]
fn guess_recovers_signed_and_large_coefficients() {
    let cases: [(&[i128], &[i128]); 8] = [
        (&[-1], &[1]),
        (&[-3, 2], &[1, 1]),
        (&[1, -1], &[1, 2]),
        (&[2_147_483_646, 1], &[1, 1]),
        (&[-2_147_483_646, 1], &[1, 1]),
        (&[2_305_843_009_213_693_951, 1], &[1, 1]),
        (&[-2_305_843_009_213_693_951, -5], &[1, 1]),
        (&[1_000_000_007, -998_244_353, 3], &[1, 2, 3]),
    ];
    for (coefficients, start) in cases {
        let seq = generate(coefficients, start, 2 * coefficients.len() + 4);
        let found = guess(&seq).expect("recurrence found");
        assert_eq!(found, coefficients, "sequence {seq:?}");
    }
}
