//! Edge inputs: 0, -1, the smallest and the largest value of each whole-number argument of each plain function,
//! and lists with a wrong length. The result is an error or a value, never a panic. The library takes whole numbers
//! only, so no NaN can enter; a value that is a float (`abc_quality`) must not be NaN.

use core::fmt::Debug;
use core::panic::AssertUnwindSafe;
use ricemath_sequences::combinatorial::*;
use ricemath_sequences::factor::*;
use ricemath_sequences::primes::*;
use ricemath_sequences::*;
use std::panic::catch_unwind;

const U64: [u64; 7] = [0, 1, 2, 3, u64::MAX, u64::MAX - 1, 1 << 63];
const U32: [u32; 6] = [0, 1, 2, 3, u32::MAX, u32::MAX - 1];
const U128: [u128; 6] = [0, 1, 2, u128::MAX, u128::MAX - 1, 1 << 127];
const I128: [i128; 7] = [0, -1, 1, i128::MIN, i128::MAX, i128::MIN + 1, 2];

/// Runs the call; a panic gives the name of the function and the input.
fn run<R: Debug, E: Debug>(name: &str, a: &dyn Debug, call: impl FnOnce() -> Result<R, E>) {
    let result = catch_unwind(AssertUnwindSafe(call));
    let result = result.unwrap_or_else(|_| panic!("panic in {name}{a:?}"));
    if let Ok(value) = result {
        let text = format!("{value:?}");
        assert!(!text.contains("NaN"), "{name}{a:?} gave {text}");
    }
}

/// One whole-number argument.
fn one<A: Copy + Debug, R: Debug, E: Debug>(
    name: &str,
    values: &[A],
    call: impl Fn(A) -> Result<R, E>,
) {
    for &x in values {
        run(name, &x, || call(x));
    }
}

/// Two whole-number arguments.
fn two<A: Copy + Debug, B: Copy + Debug, R: Debug, E: Debug>(
    name: &str,
    first: &[A],
    second: &[B],
    call: impl Fn(A, B) -> Result<R, E>,
) {
    for &x in first {
        for &y in second {
            run(name, &(x, y), || call(x, y));
        }
    }
}

type Table<T> = [(&'static str, fn(u32) -> Result<T, Error>); 10];

/// Gives a plain value the shape of the other calls.
#[expect(
    clippy::unnecessary_wraps,
    reason = "the sweep helpers take a function that gives a Result"
)]
fn ok<R>(value: R) -> Result<R, Error> {
    Ok(value)
}

#[test]
fn arithmetic_functions() {
    one("totient", &U64, totient);
    one("mobius", &U64, mobius);
    one("divisor_count", &U64, divisor_count);
    one("omega", &U64, omega);
    one("big_omega", &U64, big_omega);
    one("radical", &U64, radical);
    two("divisor_sigma", &U32, &U64, divisor_sigma::<u64>);
    two("divisor_sigma", &U32, &U64, divisor_sigma::<u128>);
    for a in U64 {
        two("abc_quality", &U64, &U64, |b, c| abc_quality(a, b, c));
    }
    // A sum that is a coprime triple, at the edge of the range.
    run("abc_quality", &"edge", || {
        abc_quality(1, u64::MAX - 1, u64::MAX)
    });
}

#[test]
fn prime_functions() {
    one("is_prime", &U64, |n| ok(is_prime(n)));
    one("is_prime_u128", &U128, |n| ok(is_prime_u128(n)));
    one("next_prime", &U64, next_prime);
    one("prev_prime", &U64, prev_prime);
    // nth_prime(u32::MAX) walks about 10^11 primes: the large index stays out of this test.
    one("nth_prime", &[0_u32, 1, 2, 3, 1_000], nth_prime);
    one("prime_count_work_len", &U64, |x| {
        ok(prime_count_work_len(x))
    });
    two("prime_count", &U64, &[0_usize, 1, 4], |x, n| {
        prime_count(x, &mut vec![0; n])
    });
    for len in [0_usize, 1, 5] {
        run("primes_into", &len, || {
            primes_into(&mut vec![0; len]);
            ok(0)
        });
    }
    for n in U128 {
        for steps in [0_u64, 1, 1_000] {
            for len in [0_usize, 1, 3] {
                run("factor_u128", &(n, steps, len), || {
                    factor_u128(n, steps, &mut vec![(0, 0); len])
                });
            }
        }
    }
    run("factor_u128", &"max_steps", || {
        factor_u128(u128::MAX, u64::MAX, &mut [(0, 0); 16])
    });
    for n in U64 {
        for len in [0_usize, 1, 3, 16] {
            run("factor", &(n, len), || factor(n, &mut vec![(0, 0); len]));
        }
    }
}

#[test]
fn combinatorial_and_elementary_functions() {
    two("binomial", &U64, &U64, binomial::<u64>);
    two("binomial", &U64, &U64, binomial::<u128>);
    let table: Table<u64> = [
        ("catalan", catalan::<u64>),
        ("bell", bell::<u64>),
        ("motzkin", motzkin::<u64>),
        ("schroeder_large", schroeder_large::<u64>),
        ("schroeder_small", schroeder_small::<u64>),
        ("factorial", factorial::<u64>),
        ("double_factorial", double_factorial::<u64>),
        ("subfactorial", subfactorial::<u64>),
        ("fibonacci", fibonacci::<u64>),
        ("lucas", lucas::<u64>),
    ];
    for (name, f) in table {
        one(name, &U32, f);
    }
    let table: Table<u128> = [
        ("catalan", catalan::<u128>),
        ("bell", bell::<u128>),
        ("motzkin", motzkin::<u128>),
        ("schroeder_large", schroeder_large::<u128>),
        ("schroeder_small", schroeder_small::<u128>),
        ("factorial", factorial::<u128>),
        ("double_factorial", double_factorial::<u128>),
        ("subfactorial", subfactorial::<u128>),
        ("fibonacci", fibonacci::<u128>),
        ("lucas", lucas::<u128>),
    ];
    for (name, f) in table {
        one(name, &U32, f);
    }
    two("stirling1", &U32, &U32, stirling1::<u64>);
    two("stirling2", &U32, &U32, stirling2::<u128>);
    two("polygonal", &U32, &U64, polygonal::<u64>);
    two("polygonal", &U32, &U64, polygonal::<u128>);
    two("pyramidal", &U32, &U64, pyramidal::<u64>);
    two("pyramidal", &U32, &U64, pyramidal::<u128>);
    two("polygonal_index", &U32, &U64, polygonal_index);
    one("fibonacci_index", &U128, |x| ok(fibonacci_index(x)));
    // The work length of zigzag is small here, so a large n is refused before any work.
    for n in U32 {
        run("zigzag_work_len", &n, || ok(zigzag_work_len(n)));
        for len in [0_usize, 1, 8] {
            run("zigzag", &(n, len), || zigzag::<u64>(n, &mut vec![0; len]));
            run("zigzag", &(n, len), || zigzag::<u128>(n, &mut vec![0; len]));
            run("bernoulli", &(n, len), || bernoulli(n, &mut vec![0; len]));
            run("genocchi", &(n, len), || genocchi(n, &mut vec![0; len]));
        }
    }
}

#[test]
fn recurrence_functions() {
    let lists: [&[i128]; 5] = [&[], &[0], &[i128::MAX, i128::MIN], &[-1, 1, -1], &I128];
    for coeffs in lists {
        for init in lists {
            // The doc says that it takes n steps, so a huge n stays out of this loop.
            for n in [0_u64, 1, 2, 3, 1_000] {
                for len in [0_usize, 2, 9] {
                    run("linear_recurrence_nth", &(coeffs, init, n, len), || {
                        linear_recurrence_nth(coeffs, init, n, &mut vec![0; len])
                    });
                }
            }
        }
    }
    let lists: [&[u64]; 5] = [&[], &[0], &[u64::MAX, u64::MAX - 1], &[1, 1], &[0, 1, 5]];
    for coeffs in lists {
        for init in lists {
            for p in [0_u64, 1, 2, u64::MAX, 1_000_003] {
                for n in [0_u64, 1, u64::MAX] {
                    run("linear_recurrence_nth_mod", &(coeffs, init, n, p), || {
                        linear_recurrence_nth_mod(coeffs, init, n, p, &mut [0; 12])
                    });
                    run("linear_recurrence_nth_mod", &(coeffs, init, n, p), || {
                        linear_recurrence_nth_mod(coeffs, init, n, p, &mut [])
                    });
                }
            }
        }
    }
    for seq in lists {
        for p in [0_u64, 1, 2, 3, u64::MAX, 1_000_003] {
            for (a, b) in [(0_usize, 0_usize), (8, 8), (8, 40), (2, 2)] {
                run("berlekamp_massey", &(seq, p, a, b), || {
                    berlekamp_massey(seq, p, &mut vec![0; a], &mut vec![0; b])
                });
            }
        }
    }
    let lists: [&[i128]; 5] = [
        &[],
        &[0],
        &[i128::MAX, i128::MIN, i128::MAX],
        &[1, 2, 4, 8, 16],
        &I128,
    ];
    for seq in lists {
        for (a, b) in [(0_usize, 0_usize), (8, 8), (8, 80), (3, 17)] {
            run("guess_linear_recurrence", &(seq, a, b), || {
                guess_linear_recurrence(seq, &mut vec![0; a], &mut vec![0; b])
            });
        }
    }
}

#[test]
fn fill_functions_and_transforms_take_any_length() {
    for len in [0_usize, 1, 2, 3, 100, 200] {
        run("fibonacci_into", &len, || {
            fibonacci_into::<u64>(&mut vec![0; len])
        });
        run("fibonacci_into", &len, || {
            fibonacci_into::<u128>(&mut vec![0; len])
        });
        run("partitions_into", &len, || {
            partitions_into::<u64>(&mut vec![0; len])
        });
        run("partitions_into", &len, || {
            partitions_into::<u128>(&mut vec![0; len])
        });
        run("distinct_partitions_into", &len, || {
            distinct_partitions_into::<u64>(&mut vec![0; len])
        });
        run("distinct_partitions_into", &len, || {
            distinct_partitions_into::<u128>(&mut vec![0; len])
        });
    }
    let lists: [&[i128]; 5] = [
        &[],
        &[i128::MIN],
        &[i128::MAX, i128::MAX],
        &I128,
        &[-1; 130],
    ];
    for a in lists {
        for out_len in [0_usize, 1, 7, 130] {
            for work_len in [0_usize, 7, 130] {
                let out = || vec![0_i128; out_len];
                let work = || vec![0_i128; work_len];
                run("binomial_transform", &(a, out_len), || {
                    binomial_transform(a, &mut out())
                });
                run("inverse_binomial_transform", &(a, out_len), || {
                    inverse_binomial_transform(a, &mut out())
                });
                run("mobius_transform", &(a, out_len), || {
                    mobius_transform(a, &mut out())
                });
                run("inverse_mobius_transform", &(a, out_len), || {
                    inverse_mobius_transform(a, &mut out())
                });
                run("euler_transform", &(a, out_len, work_len), || {
                    euler_transform(a, &mut out(), &mut work())
                });
                run("inverse_euler_transform", &(a, out_len, work_len), || {
                    inverse_euler_transform(a, &mut out(), &mut work())
                });
            }
        }
    }
}

// not here: error_kind: C-only helper of the C header, no Rust function
// not here: error_kind_name: C-only helper of the C header, no Rust function
// not here: version: C-only helper; the Rust constant VERSION has no argument
// not here: motzkin_u128: C name of the u128 form of motzkin; the generic Rust function motzkin is called with u128 above
// not here: schroeder_large_u128: C name of the u128 form of schroeder_large; the generic Rust function schroeder_large is called with u128 above
// not here: schroeder_small_u128: C name of the u128 form of schroeder_small; the generic Rust function schroeder_small is called with u128 above
// not here: zigzag_u128: C name of the u128 form of zigzag; the generic Rust function zigzag is called with u128 above
