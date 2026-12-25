//! Writes the validation report (JSON) to the path of the first argument.
use common::Report;
use ricemath_sequences::Error;
use ricemath_sequences::arithmetic::{
    big_omega, divisor_count, divisor_sigma, mobius, omega, totient,
};
use ricemath_sequences::berlekamp_massey::berlekamp_massey;
use ricemath_sequences::combinatorial::{
    bell, bernoulli, binomial, catalan, genocchi, motzkin, schroeder_large, schroeder_small,
    stirling1, stirling2, zigzag, zigzag_work_len,
};
use ricemath_sequences::elementary::{
    double_factorial, factorial, polygonal, polygonal_index, pyramidal, subfactorial,
};
use ricemath_sequences::euler_transform::{euler_transform, inverse_euler_transform};
use ricemath_sequences::fibonacci::{fibonacci, fibonacci_index, fibonacci_into, lucas};
use ricemath_sequences::guess::guess_linear_recurrence;
use ricemath_sequences::linear_recurrence::{linear_recurrence_nth, linear_recurrence_nth_mod};
use ricemath_sequences::partitions::{distinct_partitions_into, partitions_into};
use ricemath_sequences::primes::{
    is_prime, next_prime, nth_prime, prev_prime, prime_count, prime_count_work_len, primes_into,
};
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
            $l.push(line($n, "u64", common::replay($n, |$c| $e)?));
        }
        {
            type T = u128;
            $l.push(line($n, "u128", common::replay($n, |$c| $e)?));
        }
    }};
}

/// A function with one result type.
macro_rules! once {
    ($l:expr, $n:literal, $ty:literal, $c:ident => $e:expr) => {
        $l.push(line($n, $ty, common::replay($n, |$c| $e)?))
    };
}

fn transform(name: &str, f: Transform) -> std::io::Result<Report> {
    common::replay(name, |c| {
        let a: Vec<i128> = c.list(0)?;
        let mut out = vec![0_i128; c.arg(1)?];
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
    first_half(&mut l)?;
    second_half(&mut l)?;
    named_half(&mut l)?;
    let text = format!("[\n{}\n]\n", l.join(",\n"));
    std::fs::write(&path, text)
}

fn first_half(l: &mut Vec<String>) -> std::io::Result<()> {
    once!(l, "totient", "u64", c => totient(c.arg(0)?));
    once!(l, "mobius", "i8", c => mobius(c.arg(0)?));
    once!(l, "divisor_count", "u64", c => divisor_count(c.arg(0)?));
    both!(l, "divisor_sigma", c => divisor_sigma::<T>(c.arg(0)?, c.arg(1)?));
    once!(l, "omega", "u32", c => omega(c.arg(0)?));
    once!(l, "big_omega", "u32", c => big_omega(c.arg(0)?));
    once!(l, "berlekamp_massey", "u64", c => {
        let seq: Vec<u64> = c.list(0)?;
        let mut out = vec![0; c.arg(2)?];
        let mut work = vec![0; c.arg(3)?];
        berlekamp_massey(&seq, c.arg(1)?, &mut out, &mut work).map(|n| (n, out.iter().take(n).copied().collect::<Vec<_>>()))
    });
    both!(l, "binomial", c => binomial::<T>(c.arg(0)?, c.arg(1)?));
    both!(l, "catalan", c => catalan::<T>(c.arg(0)?));
    both!(l, "bell", c => bell::<T>(c.arg(0)?));
    both!(l, "stirling2", c => stirling2::<T>(c.arg(0)?, c.arg(1)?));
    both!(l, "stirling1", c => stirling1::<T>(c.arg(0)?, c.arg(1)?));
    both!(l, "factorial", c => factorial::<T>(c.arg(0)?));
    both!(l, "double_factorial", c => double_factorial::<T>(c.arg(0)?));
    both!(l, "subfactorial", c => subfactorial::<T>(c.arg(0)?));
    both!(l, "polygonal", c => polygonal::<T>(c.arg(0)?, c.arg(1)?));
    both!(l, "pyramidal", c => pyramidal::<T>(c.arg(0)?, c.arg(1)?));
    once!(l, "polygonal_index", "u64", c => polygonal_index(c.arg(0)?, c.arg(1)?));
    for (name, kind) in [
        ("euler_transform", true),
        ("inverse_euler_transform", false),
    ] {
        let r = common::replay(name, |c| {
            let a: Vec<i128> = c.list(0)?;
            let mut out = vec![0; c.arg(1)?];
            let mut work = vec![0; c.arg(2)?];
            let f = if kind {
                euler_transform
            } else {
                inverse_euler_transform
            };
            f(&a, &mut out, &mut work).map(|()| {
                out.truncate(a.len());
                out
            })
        })?;
        l.push(line(name, "i128", r));
    }
    Ok(())
}

fn second_half(l: &mut Vec<String>) -> std::io::Result<()> {
    both!(l, "fibonacci", c => fibonacci::<T>(c.arg(0)?));
    both!(l, "lucas", c => lucas::<T>(c.arg(0)?));
    both!(l, "fibonacci_into", c => {
        let mut out = vec![T::default(); c.arg(0)?];
        fibonacci_into(&mut out).map(|()| out)
    });
    once!(l, "fibonacci_index", "u32", c => Ok(fibonacci_index(c.arg(0)?)));
    once!(l, "guess_linear_recurrence", "i128", c => {
        let seq: Vec<i128> = c.list(0)?;
        let mut out = vec![0_i128; c.arg(1)?];
        let mut work = vec![0_u64; c.arg(2)?];
        guess_linear_recurrence(&seq, &mut out, &mut work)
            .map(|g| g.map(|n| (n, out.iter().take(n).copied().collect::<Vec<_>>())))
    });
    once!(l, "linear_recurrence_nth", "i128", c => {
        let mut work = vec![0_i128; c.arg(3)?];
        linear_recurrence_nth(&c.list(0)?, &c.list(1)?, c.arg(2)?, &mut work)
    });
    once!(l, "linear_recurrence_nth_mod", "u64", c => {
        let mut work = vec![0_u64; c.arg(4)?];
        linear_recurrence_nth_mod(&c.list(0)?, &c.list(1)?, c.arg(2)?, c.arg(3)?, &mut work)
    });
    both!(l, "partitions_into", c => {
        let mut out = vec![T::default(); c.arg(0)?];
        partitions_into(&mut out).map(|()| out)
    });
    both!(l, "distinct_partitions_into", c => {
        let mut out = vec![T::default(); c.arg(0)?];
        distinct_partitions_into(&mut out).map(|()| out)
    });
    once!(l, "is_prime", "bool", c => Ok(is_prime(c.arg(0)?)));
    once!(l, "next_prime", "u64", c => next_prime(c.arg(0)?));
    once!(l, "prev_prime", "u64", c => prev_prime(c.arg(0)?));
    once!(l, "primes_into", "u64", c => {
        let mut out = vec![0_u64; c.arg(0)?];
        primes_into(&mut out);
        Ok(out)
    });
    once!(l, "nth_prime", "u64", c => nth_prime(c.arg(0)?));
    let transforms: [(&str, Transform); 4] = [
        ("binomial_transform", binomial_transform),
        ("inverse_binomial_transform", inverse_binomial_transform),
        ("mobius_transform", mobius_transform),
        ("inverse_mobius_transform", inverse_mobius_transform),
    ];
    for (name, f) in transforms {
        l.push(line(name, "i128", transform(name, f)?));
    }
    Ok(())
}

/// Functions checked against `tests/generated/named_numbers.tsv` (columns `function n value`).
/// A value that does not fit the result type must give `Overflow`, as in `tests/named_numbers.rs`.
fn named_half(l: &mut Vec<String>) -> std::io::Result<()> {
    let uint = |ty: &str, name: &str, f: &dyn Fn(u32, bool) -> Result<String, Error>| {
        let fits = |v: &str| {
            if ty == "u64" {
                v.parse::<u64>().is_ok()
            } else {
                v.parse::<u128>().is_ok()
            }
        };
        common::replay_named(name, &fits, false, &|n| {
            f(u32::try_from(n).unwrap_or(u32::MAX), ty == "u64")
        })
        .map(|r| line(name, ty, r))
    };
    macro_rules! both_named {
        ($n:literal, $c:ident => $e:expr) => {
            l.push(uint("u64", $n, &|$c, _| {
                let r: Result<u64, Error> = $e;
                r.map(|v| v.to_string())
            })?);
            l.push(uint("u128", $n, &|$c, _| {
                let r: Result<u128, Error> = $e;
                r.map(|v| v.to_string())
            })?);
        };
    }
    both_named!("motzkin", n => motzkin(n));
    both_named!("schroeder_large", n => schroeder_large(n));
    both_named!("schroeder_small", n => schroeder_small(n));
    both_named!("zigzag", n => zigzag(n, &mut [0_u128; 400]));
    let name = "bernoulli";
    let r = common::replay_named(
        name,
        &|v| {
            v.split_once('/')
                .is_some_and(|(a, b)| a.parse::<i128>().is_ok() && b.parse::<u128>().is_ok())
        },
        true,
        &|n| {
            let mut w = [0_u128; 400];
            let (a, b) = bernoulli(u32::try_from(n).unwrap_or(u32::MAX), &mut w)?;
            Ok(format!("{a}/{b}"))
        },
    )?;
    l.push(line(name, "i128", r));
    let name = "genocchi";
    let r = common::replay_named(name, &|v| v.parse::<i128>().is_ok(), true, &|n| {
        let mut w = [0_u128; 400];
        genocchi(u32::try_from(n).unwrap_or(u32::MAX), &mut w).map(|v| v.to_string())
    })?;
    l.push(line(name, "i128", r));
    let r = common::replay_named(
        "zigzag_work_len",
        &|v| v.parse::<usize>().is_ok(),
        false,
        &|n| Ok(zigzag_work_len(u32::try_from(n).unwrap_or(u32::MAX)).to_string()),
    )?;
    l.push(line("zigzag_work_len", "usize", r));
    let r = common::replay_named("prime_count", &|v| v.parse::<u64>().is_ok(), false, &|x| {
        let mut w = vec![0_u64; prime_count_work_len(x)];
        prime_count(x, &mut w).map(|v| v.to_string())
    })?;
    l.push(line("prime_count", "u64", r));
    let r = common::replay_named(
        "prime_count_work_len",
        &|v| v.parse::<usize>().is_ok(),
        false,
        &|x| Ok(prime_count_work_len(x).to_string()),
    )?;
    l.push(line("prime_count_work_len", "usize", r));
    Ok(())
}

// The report uses fallible fixture parsing; the shared test helper remains assertion based.
mod common {
    use core::fmt::Display;
    use core::str::FromStr;
    use std::fs;
    use std::path::PathBuf;

    use ricemath_sequences::Error;

    /// One row of the fixture file.
    #[derive(Clone, Debug)]
    pub(crate) struct Case {
        /// The function name.
        pub(crate) function: String,
        /// The arguments as text (an integer or a list `[a,b,...]`; a buffer is its length).
        pub(crate) args: Vec<String>,
        /// `-`, `Overflow`, `NoValue` or `InvalidInput:<name>`.
        pub(crate) error: String,
        /// Route O: the outputs joined by `;`, or `-` for an error row.
        pub(crate) o: String,
        /// Route X (sympy), or `-`.
        pub(crate) x: String,
    }

    fn parse<T: FromStr>(field: &str, what: &'static str) -> Result<T, Error>
    where
        T::Err: Display,
    {
        field.parse().map_err(|_| Error::InvalidInput {
            name: what,
            reason: "invalid fixture integer",
        })
    }

    impl Case {
        fn field(&self, i: usize) -> Result<&str, Error> {
            self.args
                .get(i)
                .map(String::as_str)
                .ok_or(Error::InvalidInput {
                    name: "argument",
                    reason: "missing fixture argument",
                })
        }

        /// Argument `i` as an integer type (or a buffer length as `usize`).
        pub(crate) fn arg<T: FromStr>(&self, i: usize) -> Result<T, Error>
        where
            T::Err: Display,
        {
            parse(self.field(i)?, "argument")
        }

        /// Argument `i` as a list (`[a,b,...]`, `[]` is empty).
        pub(crate) fn list<T: FromStr>(&self, i: usize) -> Result<Vec<T>, Error>
        where
            T::Err: Display,
        {
            let field = self.field(i)?;
            let inner = field
                .strip_prefix('[')
                .and_then(|f| f.strip_suffix(']'))
                .ok_or(Error::InvalidInput {
                    name: "argument",
                    reason: "fixture argument is not a list",
                })?;
            if inner.is_empty() {
                return Ok(Vec::new());
            }
            inner.split(',').map(|v| parse(v, "list item")).collect()
        }
    }

    fn invalid(message: impl Into<String>) -> std::io::Error {
        std::io::Error::new(std::io::ErrorKind::InvalidData, message.into())
    }

    /// Reads the generated fixture and validates its columns and list syntax.
    fn read() -> std::io::Result<Vec<Case>> {
        let path: PathBuf = [
            env!("CARGO_MANIFEST_DIR"),
            "tests",
            "fixtures",
            "values.tsv",
        ]
        .iter()
        .collect();
        let text = fs::read_to_string(&path)?;
        let mut lines = text.lines().filter(|l| !l.starts_with('#'));
        if lines.next() != Some("function\targs\terror\to\tx") {
            return Err(invalid("values.tsv: missing or invalid columns"));
        }
        lines
            .map(|line| {
                let fields: Vec<&str> = line.split('\t').collect();
                let [function, args, error, o, x] = fields.as_slice() else {
                    return Err(invalid(format!("values.tsv: bad row {line:?}")));
                };
                let case = Case {
                    function: (*function).to_string(),
                    args: args.split(';').map(str::to_string).collect(),
                    error: (*error).to_string(),
                    o: (*o).to_string(),
                    x: (*x).to_string(),
                };
                for (i, arg) in case.args.iter().enumerate() {
                    if arg.starts_with('[') {
                        let _: Vec<i128> = case.list(i).map_err(|e| invalid(e.to_string()))?;
                    }
                }
                Ok(case)
            })
            .collect()
    }

    /// A result written as fixture text, with the largest value of its integer type.
    pub(crate) trait Out {
        /// The largest integer the type can hold (`u128::MAX` for the signed types: the fixture
        /// marks their overflow rows itself).
        const LIMIT: u128;
        /// The fixture text: an integer, `true`/`false`, `none`, `[a,b,...]`, or `a;b` for a pair.
        fn out(&self) -> String;
    }

    macro_rules! out_int {
    ($($t:ty => $limit:expr),*) => {$(
        impl Out for $t {
            const LIMIT: u128 = $limit;
            fn out(&self) -> String {
                self.to_string()
            }
        }
    )*};
}

    out_int!(u8 => u128::MAX, i8 => u128::MAX, u32 => u128::MAX, u64 => 0xFFFF_FFFF_FFFF_FFFF,
    u128 => u128::MAX, i128 => u128::MAX, usize => u128::MAX, bool => u128::MAX);

    impl<T: Out> Out for Option<T> {
        const LIMIT: u128 = T::LIMIT;
        fn out(&self) -> String {
            self.as_ref().map_or_else(|| "none".to_string(), Out::out)
        }
    }

    impl<T: Out> Out for Vec<T> {
        const LIMIT: u128 = T::LIMIT;
        fn out(&self) -> String {
            let items: Vec<String> = self.iter().map(Out::out).collect();
            format!("[{}]", items.join(","))
        }
    }

    impl<A: Out, B: Out> Out for (A, B) {
        const LIMIT: u128 = if A::LIMIT < B::LIMIT {
            A::LIMIT
        } else {
            B::LIMIT
        };
        fn out(&self) -> String {
            format!("{};{}", self.0.out(), self.1.out())
        }
    }

    /// The largest magnitude of the integers in an output field, or `None` when one does not fit
    /// `u128`.
    fn largest(field: &str) -> Option<u128> {
        let mut best = 0;
        for token in field.split([';', ',', '[', ']']) {
            let t = token.trim_start_matches('-');
            if t.is_empty() || !t.bytes().all(|b| b.is_ascii_digit()) {
                continue;
            }
            best = best.max(t.parse::<u128>().ok()?);
        }
        Some(best)
    }

    /// What a replay did. A test compares it with the counts of its row text.
    #[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
    pub(crate) struct Report {
        /// The rows of the function.
        pub(crate) rows: usize,
        /// The rows with an error token in the column `error`.
        pub(crate) error_rows: usize,
        /// The value rows that must give `Overflow` for the result type (above its limit).
        pub(crate) type_overflow_rows: usize,
        /// The rows with a route X value.
        pub(crate) x_rows: usize,
    }

    fn error_matches<R>(want: &str, got: &Result<R, Error>) -> bool {
        match want.strip_prefix("InvalidInput:") {
            Some(name) => matches!(got, Err(Error::InvalidInput { name: n, .. }) if *n == name),
            None if want == "NoValue" => matches!(got, Err(Error::NoValue { .. })),
            None => want == "Overflow" && matches!(got, Err(Error::Overflow { .. })),
        }
    }

    /// Replays the rows of `function` in `tests/generated/named_numbers.tsv`: a row whose value
    /// does not satisfy `fits` must give `Overflow`; any other row must give the same text.
    pub(crate) fn replay_named(
        function: &str,
        fits: &dyn Fn(&str) -> bool,
        lenient: bool,
        f: &dyn Fn(u64) -> Result<String, Error>,
    ) -> std::io::Result<Report> {
        let path: PathBuf = [
            env!("CARGO_MANIFEST_DIR"),
            "tests",
            "generated",
            "named_numbers.tsv",
        ]
        .iter()
        .collect();
        let text = fs::read_to_string(&path)?;
        let mut report = Report::default();
        let mut failures = Vec::new();
        for line in text.lines().filter(|l| !l.starts_with('#')).skip(1) {
            let fields: Vec<&str> = line.split('\t').collect();
            let [name, n, value] = fields.as_slice() else {
                return Err(invalid(format!("named_numbers.tsv: bad row {line:?}")));
            };
            if *name != function {
                continue;
            }
            let n: u64 = n
                .parse()
                .map_err(|_| invalid(format!("named_numbers.tsv: bad row {line:?}")))?;
            report.rows += 1;
            let got = f(n);
            if matches!(got, Err(Error::Overflow { .. })) {
                // As in `tests/named_numbers.rs`: the fractions and Genocchi numbers overflow
                // earlier than their value type (`lenient`); the others only when it does not fit.
                report.type_overflow_rows += 1;
                if fits(value) && !lenient {
                    failures.push(format!(
                        "{function}({n}): unexpected Overflow, want {value}"
                    ));
                }
            } else if !fits(value) || got.as_deref() != Ok(*value) {
                failures.push(format!("{function}({n}): got {got:?}, want {value}"));
            }
        }
        if report.rows == 0 {
            return Err(invalid(format!("named_numbers.tsv: no rows of {function}")));
        }
        if !failures.is_empty() {
            return Err(invalid(format!(
                "named_numbers.tsv {function}: {} failed rows:\n{}",
                failures.len(),
                failures.join("\n")
            )));
        }
        Ok(report)
    }

    /// Replays route O, route X, error rows, and output-type overflow checks.
    pub(crate) fn replay<R, F>(function: &str, f: F) -> std::io::Result<Report>
    where
        R: Out + core::fmt::Debug,
        F: Fn(&Case) -> Result<R, Error>,
    {
        let mut report = Report::default();
        let mut failures = Vec::new();
        for c in read()?.iter().filter(|c| c.function == function) {
            report.rows += 1;
            let args = &c.args;
            let mut at = format!("{function}({})", args.join(";"));
            at.truncate(160);
            let got = f(c);
            if c.error != "-" {
                report.error_rows += 1;
                if !error_matches(&c.error, &got) {
                    failures.push(format!("{at}: expected {}, got {got:?}", c.error));
                }
                continue;
            }
            if largest(&c.o).is_none_or(|v| v > R::LIMIT) {
                report.type_overflow_rows += 1;
                if !error_matches("Overflow", &got) {
                    failures.push(format!(
                        "{at}: expected Overflow for this type, got {got:?}"
                    ));
                }
                continue;
            }
            match got {
                Ok(r) => {
                    let y = r.out();
                    if y != c.o {
                        failures.push(format!("{at}: route O: got {y}, want {}", c.o));
                    }
                    if c.x != "-" {
                        report.x_rows += 1;
                        if y != c.x {
                            failures.push(format!("{at}: route X: got {y}, sympy {}", c.x));
                        }
                    }
                }
                Err(e) => failures.push(format!("{at}: expected {}, got the error {e:?}", c.o)),
            }
        }
        if report.rows == 0 {
            return Err(invalid(format!("values.tsv: no rows of {function}")));
        }
        if !failures.is_empty() {
            return Err(invalid(format!(
                "values.tsv {function}: {} failed rows:\n{}",
                failures.len(),
                failures.join("\n")
            )));
        }
        Ok(report)
    }
}

#[cfg(test)]
mod tests {
    use super::{common, first_half, named_half, second_half};

    #[test]
    fn given_fixture_rows_when_report_is_rendered_then_committed_bytes_match() {
        let mut lines = Vec::new();
        first_half(&mut lines).unwrap();
        second_half(&mut lines).unwrap();
        named_half(&mut lines).unwrap();
        let text = format!("[\n{}\n]\n", lines.join(",\n"));
        assert_eq!(text, include_str!("../docs/validation-report.json"));
    }

    #[test]
    fn given_wrong_results_when_replayed_then_report_rejects_them() {
        let error = common::replay("fibonacci", |_| Ok(false)).unwrap_err();
        assert_eq!(error.kind(), std::io::ErrorKind::InvalidData);
        assert!(error.to_string().contains("failed rows"));
    }

    #[test]
    fn given_missing_function_when_replayed_then_report_rejects_empty_coverage() {
        let error = common::replay("missing_function", |_| Ok(false)).unwrap_err();
        assert_eq!(error.kind(), std::io::ErrorKind::InvalidData);
        assert!(error.to_string().contains("no rows"));
    }
}
