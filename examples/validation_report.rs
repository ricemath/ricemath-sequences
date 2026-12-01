//! Writes the validation report (JSON) to the path of the first argument.
#[expect(
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    reason = "shared test helper reused by the validation report example"
)]
#[path = "../tests/common/mod.rs"]
mod common;

use common::Report;
use ricemath_sequences::Error;
use ricemath_sequences::arithmetic::{
    big_omega, divisor_count, divisor_sigma, mobius, omega, totient,
};
use ricemath_sequences::berlekamp_massey::berlekamp_massey;
use ricemath_sequences::combinatorial::{bell, binomial, catalan, stirling1, stirling2};
use ricemath_sequences::elementary::{
    double_factorial, factorial, polygonal, polygonal_index, pyramidal, subfactorial,
};
use ricemath_sequences::euler_transform::{euler_transform, inverse_euler_transform};
use ricemath_sequences::fibonacci::{fibonacci, fibonacci_index, fibonacci_into, lucas};
use ricemath_sequences::guess::guess_linear_recurrence;
use ricemath_sequences::linear_recurrence::{linear_recurrence_nth, linear_recurrence_nth_mod};
use ricemath_sequences::partitions::{distinct_partitions_into, partitions_into};
use ricemath_sequences::primes::{is_prime, next_prime, nth_prime, prev_prime, primes_into};
use ricemath_sequences::transform::{
    binomial_transform, inverse_binomial_transform, inverse_mobius_transform, mobius_transform,
};

type Transform = fn(&[i128], &mut [i128]) -> Result<(), Error>;

fn line(name: &str, ty: &str, r: Report) -> String {
    format!(
        "{{\"function\":\"{name}\",\"type\":\"{ty}\",\"rows\":{},\"error_rows\":{},\"type_overflow_rows\":{},\"x_rows\":{}}}",
        r.rows, r.error_rows, r.type_overflow_rows, r.x_rows
    )
}

/// A generic function: the same closure for `u64` and `u128` (`T` names the type).
macro_rules! both {
    ($l:expr, $n:literal, $c:ident => $e:expr) => {{
        {
            type T = u64;
            $l.push(line($n, "u64", common::replay($n, |$c| $e)));
        }
        {
            type T = u128;
            $l.push(line($n, "u128", common::replay($n, |$c| $e)));
        }
    }};
}

/// A function with one result type.
macro_rules! once {
    ($l:expr, $n:literal, $ty:literal, $c:ident => $e:expr) => {
        $l.push(line($n, $ty, common::replay($n, |$c| $e)))
    };
}

fn transform(name: &str, f: Transform) -> Report {
    common::replay(name, |c| {
        let a: Vec<i128> = c.list(0);
        let mut out = vec![0_i128; c.arg(1)];
        f(&a, &mut out).map(|()| {
            out.truncate(a.len());
            out
        })
    })
}

fn main() -> std::io::Result<()> {
    let Some(path) = std::env::args().nth(1) else {
        std::process::exit(2);
    };
    let mut l: Vec<String> = Vec::new();
    first_half(&mut l);
    second_half(&mut l);
    let text = format!("[\n{}\n]\n", l.join(",\n"));
    std::fs::write(&path, text)
}

fn first_half(l: &mut Vec<String>) {
    once!(l, "totient", "u64", c => totient(c.arg(0)));
    once!(l, "mobius", "i8", c => mobius(c.arg(0)));
    once!(l, "divisor_count", "u64", c => divisor_count(c.arg(0)));
    both!(l, "divisor_sigma", c => divisor_sigma::<T>(c.arg(0), c.arg(1)));
    once!(l, "omega", "u32", c => omega(c.arg(0)));
    once!(l, "big_omega", "u32", c => big_omega(c.arg(0)));
    once!(l, "berlekamp_massey", "u64", c => {
        let seq: Vec<u64> = c.list(0);
        let mut out = vec![0; c.arg(2)];
        let mut work = vec![0; c.arg(3)];
        berlekamp_massey(&seq, c.arg(1), &mut out, &mut work).map(|n| (n, out.iter().take(n).copied().collect::<Vec<_>>()))
    });
    both!(l, "binomial", c => binomial::<T>(c.arg(0), c.arg(1)));
    both!(l, "catalan", c => catalan::<T>(c.arg(0)));
    both!(l, "bell", c => bell::<T>(c.arg(0)));
    both!(l, "stirling2", c => stirling2::<T>(c.arg(0), c.arg(1)));
    both!(l, "stirling1", c => stirling1::<T>(c.arg(0), c.arg(1)));
    both!(l, "factorial", c => factorial::<T>(c.arg(0)));
    both!(l, "double_factorial", c => double_factorial::<T>(c.arg(0)));
    both!(l, "subfactorial", c => subfactorial::<T>(c.arg(0)));
    both!(l, "polygonal", c => polygonal::<T>(c.arg(0), c.arg(1)));
    both!(l, "pyramidal", c => pyramidal::<T>(c.arg(0), c.arg(1)));
    once!(l, "polygonal_index", "u64", c => polygonal_index(c.arg(0), c.arg(1)));
    for (name, kind) in [
        ("euler_transform", true),
        ("inverse_euler_transform", false),
    ] {
        let r = common::replay(name, |c| {
            let a: Vec<i128> = c.list(0);
            let mut out = vec![0; c.arg(1)];
            let mut work = vec![0; c.arg(2)];
            let f = if kind {
                euler_transform
            } else {
                inverse_euler_transform
            };
            f(&a, &mut out, &mut work).map(|()| {
                out.truncate(a.len());
                out
            })
        });
        l.push(line(name, "i128", r));
    }
}

fn second_half(l: &mut Vec<String>) {
    both!(l, "fibonacci", c => fibonacci::<T>(c.arg(0)));
    both!(l, "lucas", c => lucas::<T>(c.arg(0)));
    both!(l, "fibonacci_into", c => {
        let mut out = vec![T::default(); c.arg(0)];
        fibonacci_into(&mut out).map(|()| out)
    });
    once!(l, "fibonacci_index", "u32", c => Ok(fibonacci_index(c.arg(0))));
    once!(l, "guess_linear_recurrence", "i128", c => {
        let seq: Vec<i128> = c.list(0);
        let mut out = vec![0_i128; c.arg(1)];
        let mut work = vec![0_u64; c.arg(2)];
        guess_linear_recurrence(&seq, &mut out, &mut work)
            .map(|g| g.map(|n| (n, out.iter().take(n).copied().collect::<Vec<_>>())))
    });
    once!(l, "linear_recurrence_nth", "i128", c => {
        let mut work = vec![0_i128; c.arg(3)];
        linear_recurrence_nth(&c.list(0), &c.list(1), c.arg(2), &mut work)
    });
    once!(l, "linear_recurrence_nth_mod", "u64", c => {
        let mut work = vec![0_u64; c.arg(4)];
        linear_recurrence_nth_mod(&c.list(0), &c.list(1), c.arg(2), c.arg(3), &mut work)
    });
    both!(l, "partitions_into", c => {
        let mut out = vec![T::default(); c.arg(0)];
        partitions_into(&mut out).map(|()| out)
    });
    both!(l, "distinct_partitions_into", c => {
        let mut out = vec![T::default(); c.arg(0)];
        distinct_partitions_into(&mut out).map(|()| out)
    });
    once!(l, "is_prime", "bool", c => Ok(is_prime(c.arg(0))));
    once!(l, "next_prime", "u64", c => next_prime(c.arg(0)));
    once!(l, "prev_prime", "u64", c => prev_prime(c.arg(0)));
    once!(l, "primes_into", "u64", c => {
        let mut out = vec![0_u64; c.arg(0)];
        primes_into(&mut out);
        Ok(out)
    });
    once!(l, "nth_prime", "u64", c => nth_prime(c.arg(0)));
    let transforms: [(&str, Transform); 4] = [
        ("binomial_transform", binomial_transform),
        ("inverse_binomial_transform", inverse_binomial_transform),
        ("mobius_transform", mobius_transform),
        ("inverse_mobius_transform", inverse_mobius_transform),
    ];
    for (name, f) in transforms {
        l.push(line(name, "i128", transform(name, f)));
    }
}
