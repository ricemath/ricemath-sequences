//! The fixture file and the replay helper themselves. The accept test feeds the helper the
//! fixture values (no function of the crate), so it proves that every function of the plan
//! has consistent rows; each `should_panic` test gives the helper a broken result and expects
//! the panic with the list of failed rows.

mod common;

use common::{Case, Out};
use ricemath_sequences::Error;
use ricemath_sequences::fibonacci::fibonacci;

/// Every function of release 0.1, sorted.
const PLAN: [&str; 38] = [
    "bell",
    "berlekamp_massey",
    "big_omega",
    "binomial",
    "binomial_transform",
    "catalan",
    "distinct_partitions_into",
    "divisor_count",
    "divisor_sigma",
    "double_factorial",
    "euler_transform",
    "factorial",
    "fibonacci",
    "fibonacci_index",
    "fibonacci_into",
    "guess_linear_recurrence",
    "inverse_binomial_transform",
    "inverse_euler_transform",
    "inverse_mobius_transform",
    "is_prime",
    "linear_recurrence_nth",
    "linear_recurrence_nth_mod",
    "lucas",
    "mobius",
    "mobius_transform",
    "next_prime",
    "nth_prime",
    "omega",
    "partitions_into",
    "polygonal",
    "polygonal_index",
    "prev_prime",
    "primes_into",
    "pyramidal",
    "stirling1",
    "stirling2",
    "subfactorial",
    "totient",
];

/// A result that writes the given fixture text; `L` is its type limit.
#[derive(Debug)]
struct Echo<const L: u128>(String);

impl<const L: u128> Out for Echo<L> {
    const LIMIT: u128 = L;
    fn out(&self) -> String {
        self.0.clone()
    }
}

/// The error of an error token (the name lives as long as the program).
fn error_of(token: &str) -> Error {
    if let Some(name) = token.strip_prefix("InvalidInput:") {
        let name: &'static str = Box::leak(name.to_string().into_boxed_str());
        return Error::InvalidInput {
            name,
            reason: "echo",
        };
    }
    if token == "NoValue" {
        return Error::NoValue { reason: "echo" };
    }
    Error::Overflow { reason: "echo" }
}

/// The fixture data of a row, as the function under test would give it.
fn echo<const L: u128>(c: &Case) -> Result<Echo<L>, Error> {
    if c.error == "-" {
        Ok(Echo(c.o.clone()))
    } else {
        Err(error_of(&c.error))
    }
}

#[test]
fn the_fixture_file_holds_the_plan() {
    let mut names: Vec<String> = common::read().into_iter().map(|c| c.function).collect();
    names.sort();
    names.dedup();
    assert_eq!(names, PLAN);
}

#[test]
fn error_rows_have_a_known_token_and_no_value() {
    for c in common::read() {
        if c.error == "-" {
            assert!(c.o != "-", "{c:?}");
        } else {
            assert!(c.o == "-" && c.x == "-", "{c:?}");
            assert!(
                c.error == "Overflow"
                    || c.error == "NoValue"
                    || c.error.starts_with("InvalidInput:"),
                "{c:?}"
            );
        }
    }
}

#[test]
fn replay_accepts_the_fixture_data_of_every_function() {
    for name in PLAN {
        let r = common::replay(name, echo::<{ u128::MAX }>);
        assert!(r.rows > 0, "{name}");
    }
}

#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_a_value_above_the_type() {
    common::replay("fibonacci", echo::<0xFFFF_FFFF_FFFF_FFFF>);
}

#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_a_wrong_value() {
    common::replay("fibonacci", |c| {
        fibonacci::<u128>(c.arg(0)).map(|v| v + u128::from(v == 55))
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_a_value_where_there_is_an_overflow() {
    common::replay("fibonacci", |c| fibonacci::<u128>(c.arg::<u32>(0).min(186)));
}

#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_a_wrong_error_name() {
    common::replay("polygonal", |c| {
        echo::<{ u128::MAX }>(c).map_err(|e| match e {
            Error::InvalidInput { .. } => Error::InvalidInput {
                name: "q",
                reason: "test",
            },
            other => other,
        })
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_an_error_where_there_is_a_value() {
    common::replay("fibonacci", |c| {
        let n: u32 = c.arg(0);
        if n == 10 {
            Err(Error::Overflow { reason: "test" })
        } else {
            fibonacci::<u128>(n)
        }
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_a_value_that_differs_from_route_x() {
    common::replay("fibonacci", |c| {
        let mut e = echo::<{ u128::MAX }>(c)?;
        if c.x != "-" && c.arg::<u32>(0) == 7 {
            e.0 = "14".to_string();
        }
        Ok(e)
    });
}
