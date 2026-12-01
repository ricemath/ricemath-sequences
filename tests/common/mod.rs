//! The fixture reader and the replay helper, shared by every test file (`mod common;`).
//!
//! [`replay`] runs one function over all its rows of `tests/fixtures/values.tsv`. Every value
//! is an exact integer, so every check is an equality of text:
//!
//! - Column `error` not `-`: `InvalidInput:<name>` must give `Error::InvalidInput` with that
//!   name; `NoValue` must give `Error::NoValue`; `Overflow` must give `Error::Overflow`.
//! - Route O: the result of the function, written by [`Out`], must equal the column `o`.
//! - The type rule: when an integer of `o` is above [`Out::LIMIT`] of the result type (the
//!   largest `u64` for a `u64` result), the function must give `Error::Overflow`. The fixture
//!   holds exact values, so one row serves the `u64` and the `u128` replay.
//! - Route X: where the column `x` is not `-` (sympy), the result must equal it too.
//!
//! The helper collects every failed row and panics at the end with the text `failed rows`
//! and the list. `tests/replay_guard.rs` proves that it rejects wrong results. Route P (the
//! properties) is in the test file of each function.
//!
//! A function under test is a closure `|c: &Case| -> Result<R, Error>` with `R: Out`: it reads
//! the arguments with [`Case::arg`] and [`Case::list`] (a buffer argument is its length) and
//! returns the result, for example `|c| fibonacci::<u64>(c.arg(0))`, or, for a function that
//! fills a buffer, `|c| { let mut out = vec![0_u64; c.arg(0)]; f(&mut out).map(|()| out) }`.
//! Every test file calls [`replay`], and [`replay`] uses every item of this module.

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

fn parse<T: FromStr>(field: &str, what: &str) -> T
where
    T::Err: Display,
{
    field
        .parse()
        .unwrap_or_else(|e| panic!("bad {what} {field:?}: {e}"))
}

impl Case {
    fn field(&self, i: usize) -> &str {
        self.args
            .get(i)
            .unwrap_or_else(|| panic!("{}: no argument {i}", self.function))
    }

    /// Argument `i` as an integer type (or a buffer length as `usize`).
    pub(crate) fn arg<T: FromStr>(&self, i: usize) -> T
    where
        T::Err: Display,
    {
        parse(self.field(i), "argument")
    }

    /// Argument `i` as a list (`[a,b,...]`, `[]` is empty).
    pub(crate) fn list<T: FromStr>(&self, i: usize) -> Vec<T>
    where
        T::Err: Display,
    {
        let field = self.field(i);
        let inner = field
            .strip_prefix('[')
            .and_then(|f| f.strip_suffix(']'))
            .unwrap_or_else(|| panic!("{}: argument {i} is not a list", self.function));
        if inner.is_empty() {
            return Vec::new();
        }
        inner.split(',').map(|v| parse(v, "list item")).collect()
    }
}

/// Reads every row of `tests/fixtures/values.tsv` (the header lines `#` are skipped). Each
/// list argument must parse as a list of `i128`.
pub(crate) fn read() -> Vec<Case> {
    let path: PathBuf = [
        env!("CARGO_MANIFEST_DIR"),
        "tests",
        "fixtures",
        "values.tsv",
    ]
    .iter()
    .collect();
    let text = fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let mut lines = text.lines().filter(|l| !l.starts_with('#'));
    let head = lines.next().expect("values.tsv: no column line");
    assert_eq!(head, "function\targs\terror\to\tx", "values.tsv: columns");
    lines
        .map(|l| {
            let f: Vec<&str> = l.split('\t').collect();
            assert_eq!(f.len(), 5, "values.tsv: bad row {l:?}");
            let c = Case {
                function: f[0].to_string(),
                args: f[1].split(';').map(str::to_string).collect(),
                error: f[2].to_string(),
                o: f[3].to_string(),
                x: f[4].to_string(),
            };
            for (i, a) in c.args.iter().enumerate() {
                if a.starts_with('[') {
                    let _: Vec<i128> = c.list(i);
                }
            }
            c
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

/// Replays every row of `function` through `f(case)`. The rules are in the module doc.
pub(crate) fn replay<R, F>(function: &str, f: F) -> Report
where
    R: Out + core::fmt::Debug,
    F: Fn(&Case) -> Result<R, Error>,
{
    let mut report = Report::default();
    let mut failures = Vec::new();
    for c in read().iter().filter(|c| c.function == function) {
        report.rows += 1;
        let args: Vec<String> = (0..c.args.len()).map(|i| c.arg::<String>(i)).collect();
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
    assert!(report.rows > 0, "values.tsv: no rows of {function}");
    assert!(
        failures.is_empty(),
        "values.tsv {function}: {} failed rows:\n{}",
        failures.len(),
        failures.join("\n")
    );
    report
}
