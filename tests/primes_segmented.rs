//! Equivalence, segment boundaries and release timing for prime lists.
mod common;

use core::hint::black_box;
use core::time::Duration;
use ricemath_sequences::{Error, is_prime, next_prime, nth_prime, prev_prime, primes_into};
use std::time::Instant;

fn old_walk() -> impl Iterator<Item = u64> {
    core::iter::once(2).chain((3..=u64::MAX).step_by(2).filter(|&n| is_prime(n)))
}

fn old_fill(out: &mut [u64]) {
    for (slot, p) in out.iter_mut().zip(old_walk()) {
        *slot = p;
    }
}

fn old_nth(n: u32) -> Result<u64, Error> {
    if n == 0 {
        return Err(Error::InvalidInput {
            name: "n",
            reason: "prime indices start at 1",
        });
    }
    for (k, p) in (1..=n).zip(old_walk()) {
        if k == n {
            return Ok(p);
        }
    }
    Err(Error::Overflow {
        reason: "the requested prime does not fit u64",
    })
}

#[test]
fn old_and_new_outputs_and_errors_match() {
    common::replay("nth_prime", |c| nth_prime(c.arg(0)));
    for size in [0, 1, 2, 3, 4, 100, 1000, 7000, 15000] {
        let mut expected = vec![0; size];
        old_fill(&mut expected);
        let mut actual = vec![u64::MAX; size];
        primes_into(&mut actual);
        assert_eq!(actual, expected, "prefix length {size}");
    }
    for n in [0, 1, 2, 3, 4, 100, 1000, 7000, 15000] {
        assert_eq!(nth_prime(n), old_nth(n), "index {n}");
    }
}

#[test]
fn segment_edges_and_prime_squares_match_old_walk() {
    let expected: Vec<_> = old_walk().take_while(|&p| p <= 200_000).collect();
    let mut actual = vec![0; expected.len()];
    primes_into(&mut actual);
    assert_eq!(actual, expected);
    // Odd segments start at 3 and span 32,768 integers.
    for edge in [32_769, 65_537, 98_305, 131_073, 163_841, 196_609] {
        let position = expected.partition_point(|&p| p < edge);
        for offset in [position - 1, position, position + 1] {
            assert_eq!(
                nth_prime(u32::try_from(offset + 1).unwrap()),
                Ok(expected[offset])
            );
        }
    }
}

#[test]
fn scalar_endpoints_still_match_the_prime_definition() {
    for n in [0, 1, 2, 3, u64::MAX - 1, u64::MAX] {
        if let Ok(p) = next_prime(n) {
            assert!(p > n && is_prime(p));
        } else {
            assert!(matches!(next_prime(n), Err(Error::Overflow { .. })));
        }
        if let Ok(p) = prev_prime(n) {
            assert!(p < n && is_prime(p));
        } else {
            assert!(n <= 2);
        }
    }
}

fn best_time(mut run: impl FnMut()) -> Duration {
    (0..5)
        .map(|_| {
            let start = Instant::now();
            run();
            start.elapsed()
        })
        .min()
        .unwrap()
}

#[test]
#[ignore = "release-only benchmark: run explicitly with --release --ignored --nocapture"]
fn prime_list_timings_print_and_results_match() {
    assert!(
        !black_box(cfg!(debug_assertions)),
        "benchmark requires --release"
    );
    common::replay("nth_prime", |c| nth_prime(c.arg(0)));
    let mut expected = vec![0; 100_000];
    let old_fill_time = best_time(|| old_fill(black_box(&mut expected)));
    let mut actual = vec![0; expected.len()];
    let new_fill_time = best_time(|| primes_into(black_box(&mut actual)));
    assert_eq!(actual, expected);
    let old_nth_time = best_time(|| {
        black_box(old_nth(black_box(100_000))).unwrap();
    });
    let new_nth_time = best_time(|| {
        black_box(nth_prime(black_box(100_000))).unwrap();
    });
    assert_eq!(
        nth_prime(100_000),
        expected
            .last()
            .copied()
            .ok_or(Error::NoValue { reason: "empty" })
    );
    // The ratio depends on the processor, so it is printed and not asserted.
    println!(
        "primes_into: old={old_fill_time:?}, new={new_fill_time:?}, ratio={:.1}",
        old_fill_time.as_secs_f64() / new_fill_time.as_secs_f64()
    );
    println!(
        "nth_prime: old={old_nth_time:?}, new={new_nth_time:?}, ratio={:.1}",
        old_nth_time.as_secs_f64() / new_nth_time.as_secs_f64()
    );
}
