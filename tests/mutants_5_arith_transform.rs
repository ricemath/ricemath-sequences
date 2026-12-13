//! Tests that kill mutants of the Berlekamp-Massey work-buffer size check.

use ricemath_sequences::{berlekamp_massey, Error};

/// The work buffer needs exactly `2 (len + 1)` words: one word less is an error.
#[test]
fn berlekamp_massey_work_buffer_boundary() {
    let seq = [0_u64, 1, 1, 2, 3, 5];
    let mut out = [0_u64; 6];
    let mut short = [0_u64; 13];
    let r = berlekamp_massey(&seq, 101, &mut out, &mut short);
    assert!(matches!(r, Err(Error::InvalidInput { .. })), "{r:?}");
    let mut exact = [0_u64; 14];
    assert_eq!(berlekamp_massey(&seq, 101, &mut out, &mut exact), Ok(2));
    assert_eq!(&out[..2], &[1, 1]);
}

/// An empty sequence still needs a work buffer of two words.
#[test]
fn berlekamp_massey_empty_sequence_work_boundary() {
    let mut out: [u64; 0] = [];
    let mut work = [0_u64; 1];
    let r = berlekamp_massey(&[], 101, &mut out, &mut work);
    assert!(matches!(r, Err(Error::InvalidInput { .. })), "{r:?}");
}
