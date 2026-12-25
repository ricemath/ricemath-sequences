//! The pyo3 extension module `pyrmathsequences._native_pyo3`.
//!
//! This row adds the exception classes only. Each class has the name, the bases, the
//! fields and the status number of the class in `python/pyrmathsequences/_errors.py`, and
//! each core [`Error`] raises the class that the ctypes layer raises for the same C status.

use pyo3::IntoPyObjectExt;
use pyo3::exceptions::PyException;
use pyo3::prelude::*;
use pyo3::types::{PyBytes, PyDict, PyTuple};
use ricemath_sequences::Error;

mod keep;

/// One exception class: name, base class names and docstring.
type ClassSpec = (&'static str, &'static [&'static str], &'static str);

/// The classes, in the order and with the bases and docstrings of
/// `python/pyrmathsequences/_errors.py`. A base name is a class of this module or a builtin.
const CLASSES: [ClassSpec; 7] = [
    (
        "SequencesError",
        &["Exception"],
        "Base class: status, kind and the text of the detail of one failed call.",
    ),
    (
        "InvalidInputError",
        &["SequencesError", "ValueError"],
        "Kind 1: a domain or buffer-length error.",
    ),
    (
        "SequencesOverflowError",
        &["SequencesError", "ArithmeticError"],
        "Kind 2: the exact result or a required intermediate does not fit.",
    ),
    (
        "NoValueError",
        &["SequencesError", "ArithmeticError"],
        "Kind 3: the core cannot supply a value.",
    ),
    (
        "NullPointerError",
        &["SequencesError", "ValueError"],
        "Kind 4: a required pointer is null.",
    ),
    (
        "PanicError",
        &["SequencesError"],
        "Kind 5: an internal panic was caught.",
    ),
    (
        "UnknownError",
        &["SequencesError"],
        "Kind 6: an unknown core error variant.",
    ),
];

/// The smallest status that names a parameter.
const POSITIONED: i64 = 256;
/// Bits of the detail field `set`, in the order of the C struct.
const EXPECTED: u32 = 1;
/// Bit of `found` in the detail field `set`.
const FOUND: u32 = 2;
/// Bit of `index` in the detail field `set`.
const INDEX: u32 = 4;
/// Bit of `expected_value` in the detail field `set`.
const EXPECTED_VALUE: u32 = 8;
/// Bit of `found_value` in the detail field `set`.
const FOUND_VALUE: u32 = 16;

/// C status kind of a core `Error::InvalidInput`.
const INVALID_INPUT: i32 = 1;
/// C status kind of a core `Error::Overflow`.
const OVERFLOW: i32 = 2;
/// C status kind of a core `Error::NoValue`.
const NO_VALUE: i32 = 3;
/// C status kind of a null pointer.
const NULL_POINTER: i32 = 4;
/// C status kind of a caught panic.
const PANIC: i32 = 5;
/// C status kind of an unknown core error.
const UNKNOWN_ERROR: i32 = 6;

/// Byte size of the C detail field `field`, with its terminating zero.
const FIELD_BYTES: usize = 32;
/// Byte size of the C detail field `reason`, with its terminating zero.
const REASON_BYTES: usize = 128;

/// The status and the text of one failed call, as the C layer encodes them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Fault<'a> {
    /// Full status: the kind in the low byte, the parameter position plus one above it.
    code: i32,
    /// Argument name; empty when the error names no argument.
    field: &'a str,
    /// Explanation.
    reason: &'a str,
}

/// Adds the position of a parameter to a status kind, as `capi` does.
fn positioned(kind: i32, position: Option<usize>) -> i32 {
    position
        .and_then(|p| i32::try_from(p).ok())
        .and_then(|p| p.checked_add(1))
        .and_then(|p| p.checked_mul(256))
        .and_then(|p| p.checked_add(kind))
        .unwrap_or(kind)
}

/// Maps a core error to the C status, the argument name and the reason.
///
/// `params` holds, for each parameter in C order, the names that the core may use for it.
fn fault_of<S: AsRef<str>>(e: &Error, params: &[Vec<S>]) -> Fault<'static> {
    let (kind, field, reason) = match *e {
        Error::InvalidInput { name, reason } => (INVALID_INPUT, name, reason),
        Error::Overflow { reason } => (OVERFLOW, "", reason),
        Error::NoValue { reason } => (NO_VALUE, "", reason),
        _ => (UNKNOWN_ERROR, "", "the library returned an unknown error"),
    };
    let position = params
        .iter()
        .position(|names| !field.is_empty() && names.iter().any(|n| n.as_ref() == field));
    Fault {
        code: positioned(kind, position),
        field,
        reason,
    }
}

/// The class name that the ctypes layer raises for a status.
fn class_name(code: i32) -> &'static str {
    match code & 255 {
        INVALID_INPUT => "InvalidInputError",
        OVERFLOW => "SequencesOverflowError",
        NO_VALUE => "NoValueError",
        NULL_POINTER => "NullPointerError",
        PANIC => "PanicError",
        UNKNOWN_ERROR => "UnknownError",
        _ => "SequencesError",
    }
}

/// The kind name of a status, as `rm_sequences_error_kind_name` returns it.
fn kind_name(code: i32) -> &'static str {
    match code & 255 {
        0 => "ok",
        INVALID_INPUT => "invalid_input",
        OVERFLOW => "overflow",
        NO_VALUE => "no_value",
        NULL_POINTER => "null_pointer",
        PANIC => "panic",
        UNKNOWN_ERROR => "unknown_error",
        _ => "unknown",
    }
}

/// The bytes of `value` that a C buffer of `size` bytes keeps, cut at a character boundary.
fn clip(value: &str, size: usize) -> &[u8] {
    let mut end = value.len().min(size.saturating_sub(1));
    while !value.is_char_boundary(end) {
        end -= 1;
    }
    value.as_bytes().get(..end).unwrap_or_default()
}

/// Builds the exception instance of a fault from the classes of `module`.
fn fault_to_pyerr(module: &Bound<'_, PyModule>, fault: Fault<'_>) -> PyErr {
    let build = || -> PyResult<PyErr> {
        let py = module.py();
        let detail = PyDict::new(py);
        detail.set_item("set", 0_u32)?;
        detail.set_item("expected", 0_u64)?;
        detail.set_item("found", 0_u64)?;
        detail.set_item("index", 0_u64)?;
        detail.set_item("expected_value", 0.0_f64)?;
        detail.set_item("found_value", 0.0_f64)?;
        detail.set_item("field", PyBytes::new(py, clip(fault.field, FIELD_BYTES)))?;
        detail.set_item("reason", PyBytes::new(py, clip(fault.reason, REASON_BYTES)))?;
        let namespace = py
            .import("types")?
            .getattr("SimpleNamespace")?
            .call((), Some(&detail))?;
        let class = module.getattr(class_name(fault.code))?;
        let instance = class.call1((fault.code, kind_name(fault.code), namespace))?;
        Ok(PyErr::from_value(instance))
    };
    build().unwrap_or_else(|error| error)
}

/// Converts a core error to the exception that the ctypes layer raises for the same status.
fn to_pyerr<S: AsRef<str>>(module: &Bound<'_, PyModule>, e: &Error, params: &[Vec<S>]) -> PyErr {
    fault_to_pyerr(module, fault_of(e, params))
}

/// Test hook: raises the exception of one core error variant.
///
/// `variant` is `invalid_input` (argument `n`), `overflow` or `no_value`; `params` are
/// the parameter names in C order, as for [`fault_of`].
#[pyfunction]
#[pyo3(pass_module)]
#[pyo3(name = "_raise_core_error")]
fn raise_core_error(
    module: &Bound<'_, PyModule>,
    variant: &str,
    params: &Bound<'_, PyAny>,
) -> PyResult<()> {
    let params: Vec<Vec<String>> = params.extract()?;
    let error = match variant {
        "invalid_input" => Error::InvalidInput {
            name: "n",
            reason: "the argument is outside the domain",
        },
        "overflow" => Error::Overflow {
            reason: "the exact result does not fit",
        },
        "no_value" => Error::NoValue {
            reason: "there is no value",
        },
        _ => {
            return Err(pyo3::exceptions::PyValueError::new_err(format!(
                "unknown variant {variant}"
            )));
        }
    };
    Err(to_pyerr(module, &error, &params))
}

/// Test hook: raises the exception of a full C status with an argument name and a reason.
#[pyfunction]
#[pyo3(pass_module)]
#[pyo3(name = "_raise_status")]
fn raise_status(
    module: &Bound<'_, PyModule>,
    code: i32,
    field: &str,
    reason: &str,
) -> PyResult<()> {
    Err(fault_to_pyerr(
        module,
        Fault {
            code,
            field,
            reason,
        },
    ))
}

/// `SequencesError.__init__`: copies the fields of the detail, as the ctypes class does.
///
/// `detail` has the attributes of the C struct `RmSequencesErrorDetail`.
#[pyfunction]
#[pyo3(name = "__init__")]
fn init_error(
    slf: &Bound<'_, PyAny>,
    status: i64,
    kind_name: &str,
    detail: &Bound<'_, PyAny>,
) -> PyResult<()> {
    let py = slf.py();
    let set: u32 = detail.getattr("set")?.extract()?;
    let text = |key: &str| -> PyResult<String> {
        detail
            .getattr(key)?
            .call_method1("decode", ("utf-8", "replace"))?
            .extract()
    };
    let name = text("field")?;
    let reason = text("reason")?;
    slf.setattr("status", status)?;
    slf.setattr("kind", status & 255)?;
    slf.setattr("kind_name", kind_name)?;
    slf.setattr("name", &name)?;
    slf.setattr("reason", &reason)?;
    slf.setattr(
        "position",
        (status >= POSITIONED).then(|| (status >> 8) - 1),
    )?;
    slf.setattr("set", detail.getattr("set")?)?;
    for (flag, key) in [
        (EXPECTED, "expected"),
        (FOUND, "found"),
        (INDEX, "index"),
        (EXPECTED_VALUE, "expected_value"),
        (FOUND_VALUE, "found_value"),
    ] {
        if set & flag == 0 {
            slf.setattr(key, py.None())?;
        } else {
            slf.setattr(key, detail.getattr(key)?)?;
        }
    }
    py.get_type::<PyException>()
        .call_method1("__init__", (slf, format!("{kind_name}: {name}: {reason}")))?;
    Ok(())
}

/// Creates the exception classes of [`CLASSES`] in `m`.
fn add_classes(m: &Bound<'_, PyModule>) -> PyResult<()> {
    let py = m.py();
    let builtins = py.import("builtins")?;
    let make_type = builtins.getattr("type")?;
    let init = py
        .import("functools")?
        .getattr("partialmethod")?
        .call1((wrap_pyfunction!(init_error, m)?,))?;
    let module_name = m.name()?;
    for (name, base_names, doc) in CLASSES {
        let bases = base_names
            .iter()
            .map(|base| {
                if m.hasattr(*base)? {
                    m.getattr(*base)
                } else {
                    builtins.getattr(*base)
                }
            })
            .collect::<PyResult<Vec<_>>>()?;
        let namespace = PyDict::new(py);
        namespace.set_item("__doc__", doc)?;
        namespace.set_item("__module__", &module_name)?;
        if name == "SequencesError" {
            namespace.set_item("__init__", &init)?;
        }
        let class = make_type.call1((name, PyTuple::new(py, bases)?, namespace))?;
        m.add(name, class)?;
    }
    Ok(())
}

/// One integer type of the C boundary: byte size, signedness and decoding.
trait Elem: Copy + Default + Send + 'static {
    /// Byte size, as `_TYPES` of the ctypes layer gives it.
    const SIZE: usize;
    /// Signedness, as `_TYPES` of the ctypes layer gives it.
    const SIGNED: bool;
    /// Decodes `SIZE` little-endian bytes.
    fn from_le(bytes: &[u8]) -> Self;
    /// Reads a one-dimensional buffer of a matching item type, else `None`.
    fn from_buffer(_obj: &Bound<'_, PyAny>) -> Option<Vec<Self>> {
        None
    }
}

/// Implements [`Elem`] for a primitive integer type.
macro_rules! elem {
    ($t:ty, $signed:literal) => {
        impl Elem for $t {
            const SIZE: usize = size_of::<$t>();
            const SIGNED: bool = $signed;
            fn from_le(bytes: &[u8]) -> Self {
                <[u8; size_of::<$t>()]>::try_from(bytes)
                    .map(<$t>::from_le_bytes)
                    .unwrap_or_default()
            }
        }
    };
}
elem!(u32, false);
elem!(usize, false);
elem!(u128, false);

impl Elem for u64 {
    const SIZE: usize = 8;
    const SIGNED: bool = false;
    fn from_le(bytes: &[u8]) -> Self {
        <[u8; 8]>::try_from(bytes)
            .map(u64::from_le_bytes)
            .unwrap_or_default()
    }
    fn from_buffer(obj: &Bound<'_, PyAny>) -> Option<Vec<Self>> {
        buffer_items::<u64>(obj)
    }
}

impl Elem for i128 {
    const SIZE: usize = 16;
    const SIGNED: bool = true;
    fn from_le(bytes: &[u8]) -> Self {
        <[u8; 16]>::try_from(bytes)
            .map(i128::from_le_bytes)
            .unwrap_or_default()
    }
    fn from_buffer(obj: &Bound<'_, PyAny>) -> Option<Vec<Self>> {
        buffer_items::<i64>(obj)
            .map(|v| v.into_iter().map(i128::from).collect())
            .or_else(|| buffer_items::<u64>(obj).map(|v| v.into_iter().map(i128::from).collect()))
    }
}

/// The items of a one-dimensional Python buffer whose item type is `T`, else `None`.
///
/// Any other buffer (bytes, other item types, more dimensions) takes the iteration path,
/// which gives the values and errors of the ctypes layer.
fn buffer_items<T: pyo3::buffer::Element + Copy>(obj: &Bound<'_, PyAny>) -> Option<Vec<T>> {
    let buffer = pyo3::buffer::PyBuffer::<T>::get(obj).ok()?;
    if buffer.dimensions() != 1 {
        return None;
    }
    buffer.to_vec(obj.py()).ok()
}

/// Encodes one integer argument as the ctypes layer does:
/// `operator.index(value).to_bytes(SIZE, "little", signed=SIGNED)`.
fn int<T: Elem>(obj: &Bound<'_, PyAny>) -> PyResult<T> {
    let py = obj.py();
    let index = py.import("operator")?.getattr("index")?.call1((obj,))?;
    let kwargs = PyDict::new(py);
    kwargs.set_item("signed", T::SIGNED)?;
    let bytes = index.call_method("to_bytes", (T::SIZE, "little"), Some(&kwargs))?;
    let bytes = bytes.cast::<PyBytes>()?;
    Ok(T::from_le(bytes.as_bytes()))
}

/// Encodes one slice argument: a matching buffer directly, else `list(value)` item by item.
fn sequence<T: Elem>(obj: &Bound<'_, PyAny>) -> PyResult<Vec<T>> {
    if let Some(items) = T::from_buffer(obj) {
        return Ok(items);
    }
    let items = obj
        .py()
        .import("builtins")?
        .getattr("list")?
        .call1((obj,))?;
    items.try_iter()?.map(|item| int::<T>(&item?)).collect()
}

/// A zeroed caller buffer of `count` items.
fn zeros<T: Elem>(count: usize) -> PyResult<Vec<T>> {
    let mut out = Vec::new();
    out.try_reserve_exact(count)
        .map_err(|_| pyo3::exceptions::PyMemoryError::new_err(()))?;
    out.resize(count, T::default());
    Ok(out)
}

/// Runs pure math with the GIL released and maps a core error or a panic to the class
/// that the ctypes layer raises. `params` are the C parameter names, in C order.
fn allow_threads<T: Send>(
    module: &Bound<'_, PyModule>,
    params: &[&str],
    call: impl FnOnce() -> Result<T, Error> + Send,
) -> PyResult<T> {
    let outcome = module
        .py()
        .detach(move || std::panic::catch_unwind(core::panic::AssertUnwindSafe(call)));
    match outcome {
        Ok(Ok(value)) => Ok(value),
        Ok(Err(e)) => {
            let names: Vec<Vec<&str>> = params.iter().map(|p| vec![*p]).collect();
            Err(to_pyerr(module, &e, &names))
        }
        Err(_) => Err(fault_to_pyerr(
            module,
            Fault {
                code: PANIC,
                field: "",
                reason: "the library had an internal error",
            },
        )),
    }
}

/// A function of integer arguments with one scalar or optional result.
macro_rules! scalar {
    ($doc:literal, $name:ident, ($($p:ident: $t:ty),*), $params:expr, $body:expr) => {
        #[doc = $doc]
        #[pyfunction]
        #[pyo3(pass_module)]
        fn $name(module: &Bound<'_, PyModule>, $($p: &Bound<'_, PyAny>),*) -> PyResult<Py<PyAny>> {
            $(let $p: $t = int($p)?;)*
            allow_threads(module, $params, move || $body)?.into_py_any(module.py())
        }
    };
}

scalar!("Euler totient.", totient, (n: u64), &["n", "out"], ricemath_sequences::totient(n));
scalar!("Moebius sign.", mobius, (n: u64), &["n", "out"], ricemath_sequences::mobius(n));
scalar!("Number of divisors.", divisor_count, (n: u64), &["n", "out"],
    ricemath_sequences::divisor_count(n));
scalar!("Sum of k-th powers of divisors.", divisor_sigma, (k: u32, n: u64), &["k", "n", "out"],
    ricemath_sequences::divisor_sigma::<u64>(k, n));
scalar!("Distinct prime factors.", omega, (n: u64), &["n", "out"], ricemath_sequences::omega(n));
scalar!("Prime factors with multiplicity.", big_omega, (n: u64), &["n", "out"],
    ricemath_sequences::big_omega(n));
scalar!("Binomial coefficient.", binomial, (n: u64, k: u64), &["n", "k", "out"],
    ricemath_sequences::binomial::<u64>(n, k));
scalar!("Catalan number.", catalan, (n: u32), &["n", "out"],
    ricemath_sequences::catalan::<u64>(n));
scalar!("Bell number.", bell, (n: u32), &["n", "out"], ricemath_sequences::bell::<u64>(n));
scalar!("Stirling number of the second kind.", stirling2, (n: u32, k: u32), &["n", "k", "out"],
    ricemath_sequences::stirling2::<u64>(n, k));
scalar!("Unsigned Stirling number of the first kind.", stirling1, (n: u32, k: u32),
    &["n", "k", "out"], ricemath_sequences::stirling1::<u64>(n, k));
scalar!("Factorial.", factorial, (n: u32), &["n", "out"], ricemath_sequences::factorial::<u64>(n));
scalar!("Double factorial.", double_factorial, (n: u32), &["n", "out"],
    ricemath_sequences::double_factorial::<u64>(n));
scalar!("Subfactorial.", subfactorial, (n: u32), &["n", "out"],
    ricemath_sequences::subfactorial::<u64>(n));
scalar!("The n-th s-gonal number.", polygonal, (s: u32, n: u64), &["s", "n", "out"],
    ricemath_sequences::polygonal::<u64>(s, n));
scalar!("The n-th s-gonal pyramidal number.", pyramidal, (s: u32, n: u64), &["s", "n", "out"],
    ricemath_sequences::pyramidal::<u64>(s, n));
scalar!("Index of x among s-gonal numbers, or None.", polygonal_index, (s: u32, x: u64),
    &["s", "x", "out", "found"], ricemath_sequences::polygonal_index(s, x));
scalar!("Fibonacci number.", fibonacci, (n: u32), &["n", "out"],
    ricemath_sequences::fibonacci::<u64>(n));
scalar!("Lucas number.", lucas, (n: u32), &["n", "out"], ricemath_sequences::lucas::<u64>(n));
scalar!("Index of x among Fibonacci numbers, or None.", fibonacci_index, (x: u128),
    &["x", "out", "found"], Ok(ricemath_sequences::fibonacci_index(x)));
scalar!("Primality.", is_prime, (n: u64), &["n", "out"], Ok(ricemath_sequences::is_prime(n)));
scalar!("Prime test of a 128-bit integer: 0 composite, 1 prime, 2 probable prime.",
    is_prime_u128, (n: u128), &["n", "out"], {
        use ricemath_sequences::factor::PrimeTest;
        match ricemath_sequences::factor::is_prime_u128(n) {
            PrimeTest::Composite => Ok(0_i32),
            PrimeTest::Prime => Ok(1_i32),
            PrimeTest::ProbablePrime => Ok(2_i32),
            _ => Err(Error::NoValue { reason: "the library returned an unknown prime test result" }),
        }
    });
scalar!("Prime factors of n as (prime, exponent) pairs in ascending order.", factor, (n: u64),
    &["n", "primes"], {
        let mut pairs = [(0_u64, 0_u32); 16];
        let count = ricemath_sequences::factor::factor(n, &mut pairs)?;
        Ok(pairs[..count].to_vec())
    });
scalar!("Prime factors of a 128-bit n within max_steps rho steps: (pairs, rest).", factor_u128,
    (n: u128, max_steps: u64), &["n", "max_steps", "primes"], {
        let mut pairs = [(0_u128, 0_u32); 40];
        let r = ricemath_sequences::factor::factor_u128(n, max_steps, &mut pairs)?;
        Ok((pairs[..r.count].to_vec(), r.rest))
    });
scalar!("Radical of n: the product of its distinct primes.", radical, (n: u64), &["n", "out"],
    ricemath_sequences::factor::radical(n));
scalar!("Quality ln(c) / ln(radical(a b c)) of an abc triple.", abc_quality,
    (a: u64, b: u64, c: u64), &["a", "b", "c", "out"],
    ricemath_sequences::factor::abc_quality(a, b, c));
scalar!("Smallest prime greater than n.", next_prime, (n: u64), &["n", "out"],
    ricemath_sequences::next_prime(n));
scalar!("Largest prime less than n.", prev_prime, (n: u64), &["n", "out"],
    ricemath_sequences::prev_prime(n));
scalar!("Prime at the one-based index n.", nth_prime, (n: u32), &["n", "out"],
    ricemath_sequences::nth_prime(n));

/// A prefix fill of `out` items.
fn fill(
    module: &Bound<'_, PyModule>,
    out: &Bound<'_, PyAny>,
    call: impl FnOnce(&mut [u64]) -> Result<(), Error> + Send,
) -> PyResult<Py<PyAny>> {
    let mut buffer = zeros::<u64>(int(out)?)?;
    let buffer = allow_threads(module, &["out", "out_len"], move || {
        call(&mut buffer)?;
        Ok(buffer)
    })?;
    buffer.into_py_any(module.py())
}

/// Fills a list of `out` Fibonacci numbers.
#[pyfunction]
#[pyo3(pass_module)]
fn fibonacci_into(module: &Bound<'_, PyModule>, out: &Bound<'_, PyAny>) -> PyResult<Py<PyAny>> {
    fill(module, out, |b| {
        ricemath_sequences::fibonacci_into::<u64>(b)
    })
}

/// Fills a list of `out` partition numbers.
#[pyfunction]
#[pyo3(pass_module)]
fn partitions_into(module: &Bound<'_, PyModule>, out: &Bound<'_, PyAny>) -> PyResult<Py<PyAny>> {
    fill(module, out, |b| {
        ricemath_sequences::partitions_into::<u64>(b)
    })
}

/// Fills a list of `out` distinct partition numbers.
#[pyfunction]
#[pyo3(pass_module)]
fn distinct_partitions_into(
    module: &Bound<'_, PyModule>,
    out: &Bound<'_, PyAny>,
) -> PyResult<Py<PyAny>> {
    fill(module, out, |b| {
        ricemath_sequences::distinct_partitions_into::<u64>(b)
    })
}

/// Fills a list of the first `out` primes.
#[pyfunction]
#[pyo3(pass_module)]
fn primes_into(module: &Bound<'_, PyModule>, out: &Bound<'_, PyAny>) -> PyResult<Py<PyAny>> {
    fill(module, out, |b| {
        ricemath_sequences::primes_into(b);
        Ok(())
    })
}

/// A transform of an `i128` sequence into `out` items, cut to the input length.
fn transform(
    module: &Bound<'_, PyModule>,
    (a, out): (&Bound<'_, PyAny>, &Bound<'_, PyAny>),
    params: &[&str],
    call: impl FnOnce(&[i128], &mut [i128]) -> Result<(), Error> + Send,
) -> PyResult<Py<PyAny>> {
    let a = sequence::<i128>(a)?;
    let mut buffer = zeros::<i128>(int(out)?)?;
    let mut buffer = allow_threads(module, params, move || {
        call(&a, &mut buffer)?;
        buffer.truncate(a.len());
        Ok(buffer)
    })?;
    buffer.shrink_to_fit();
    buffer.into_py_any(module.py())
}

/// C parameter names of a transform without work storage.
const TRANSFORM: &[&str] = &["a", "a_len", "out", "out_len"];

/// Binomial transform of `a`.
#[pyfunction]
#[pyo3(pass_module)]
fn binomial_transform(
    module: &Bound<'_, PyModule>,
    a: &Bound<'_, PyAny>,
    out: &Bound<'_, PyAny>,
) -> PyResult<Py<PyAny>> {
    transform(module, (a, out), TRANSFORM, |a, o| {
        ricemath_sequences::binomial_transform(a, o)
    })
}

/// Inverse binomial transform of `a`.
#[pyfunction]
#[pyo3(pass_module)]
fn inverse_binomial_transform(
    module: &Bound<'_, PyModule>,
    a: &Bound<'_, PyAny>,
    out: &Bound<'_, PyAny>,
) -> PyResult<Py<PyAny>> {
    transform(module, (a, out), TRANSFORM, |a, o| {
        ricemath_sequences::inverse_binomial_transform(a, o)
    })
}

/// Moebius transform of `a`.
#[pyfunction]
#[pyo3(pass_module)]
fn mobius_transform(
    module: &Bound<'_, PyModule>,
    a: &Bound<'_, PyAny>,
    out: &Bound<'_, PyAny>,
) -> PyResult<Py<PyAny>> {
    transform(module, (a, out), TRANSFORM, |a, o| {
        ricemath_sequences::mobius_transform(a, o)
    })
}

/// Inverse Moebius transform of `a`.
#[pyfunction]
#[pyo3(pass_module)]
fn inverse_mobius_transform(
    module: &Bound<'_, PyModule>,
    a: &Bound<'_, PyAny>,
    out: &Bound<'_, PyAny>,
) -> PyResult<Py<PyAny>> {
    transform(module, (a, out), TRANSFORM, |a, o| {
        ricemath_sequences::inverse_mobius_transform(a, o)
    })
}

/// Euler transform of `a` with `out` and `work` items.
#[pyfunction]
#[pyo3(pass_module)]
fn euler_transform(
    module: &Bound<'_, PyModule>,
    a: &Bound<'_, PyAny>,
    out: &Bound<'_, PyAny>,
    work: &Bound<'_, PyAny>,
) -> PyResult<Py<PyAny>> {
    let a = sequence::<i128>(a)?;
    let mut buffer = zeros::<i128>(int(out)?)?;
    let mut scratch = zeros::<i128>(int(work)?)?;
    let params = &["a", "a_len", "out", "out_len", "work", "work_len"];
    let buffer = allow_threads(module, params, move || {
        ricemath_sequences::euler_transform(&a, &mut buffer, &mut scratch)?;
        buffer.truncate(a.len());
        Ok(buffer)
    })?;
    buffer.into_py_any(module.py())
}

/// Inverse Euler transform of `b` with `out` and `work` items.
#[pyfunction]
#[pyo3(pass_module)]
fn inverse_euler_transform(
    module: &Bound<'_, PyModule>,
    b: &Bound<'_, PyAny>,
    out: &Bound<'_, PyAny>,
    work: &Bound<'_, PyAny>,
) -> PyResult<Py<PyAny>> {
    let b = sequence::<i128>(b)?;
    let mut buffer = zeros::<i128>(int(out)?)?;
    let mut scratch = zeros::<i128>(int(work)?)?;
    let params = &["b", "b_len", "out", "out_len", "work", "work_len"];
    let buffer = allow_threads(module, params, move || {
        ricemath_sequences::inverse_euler_transform(&b, &mut buffer, &mut scratch)?;
        buffer.truncate(b.len());
        Ok(buffer)
    })?;
    buffer.into_py_any(module.py())
}

/// Shortest recurrence over GF(p) of `seq`: the coefficients.
#[pyfunction]
#[pyo3(pass_module)]
fn berlekamp_massey(
    module: &Bound<'_, PyModule>,
    seq: &Bound<'_, PyAny>,
    p: &Bound<'_, PyAny>,
    out: &Bound<'_, PyAny>,
    work: &Bound<'_, PyAny>,
) -> PyResult<Py<PyAny>> {
    let seq = sequence::<u64>(seq)?;
    let p: u64 = int(p)?;
    let mut buffer = zeros::<u64>(int(out)?)?;
    let mut scratch = zeros::<u64>(int(work)?)?;
    let params = &[
        "seq", "seq_len", "p", "out", "out_len", "work", "work_len", "written",
    ];
    let buffer = allow_threads(module, params, move || {
        let written = ricemath_sequences::berlekamp_massey(&seq, p, &mut buffer, &mut scratch)?;
        buffer.truncate(written);
        Ok(buffer)
    })?;
    buffer.into_py_any(module.py())
}

/// Shortest integer linear recurrence of `seq`: the coefficients, or None.
#[pyfunction]
#[pyo3(pass_module)]
fn guess_linear_recurrence(
    module: &Bound<'_, PyModule>,
    seq: &Bound<'_, PyAny>,
    out: &Bound<'_, PyAny>,
    work: &Bound<'_, PyAny>,
) -> PyResult<Py<PyAny>> {
    let seq = sequence::<i128>(seq)?;
    let mut buffer = zeros::<i128>(int(out)?)?;
    let mut scratch = zeros::<u64>(int(work)?)?;
    let params = &[
        "seq", "seq_len", "out", "out_len", "work", "work_len", "written", "found",
    ];
    let result = allow_threads(module, params, move || {
        let written = ricemath_sequences::guess_linear_recurrence(&seq, &mut buffer, &mut scratch)?;
        Ok(written.map(|w| {
            buffer.truncate(w);
            buffer
        }))
    })?;
    result.into_py_any(module.py())
}

/// Term `n` of a linear recurrence, checked in i128.
#[pyfunction]
#[pyo3(pass_module)]
fn linear_recurrence_nth(
    module: &Bound<'_, PyModule>,
    coeffs: &Bound<'_, PyAny>,
    init: &Bound<'_, PyAny>,
    n: &Bound<'_, PyAny>,
    work: &Bound<'_, PyAny>,
) -> PyResult<Py<PyAny>> {
    let coeffs = sequence::<i128>(coeffs)?;
    let init = sequence::<i128>(init)?;
    let n: u64 = int(n)?;
    let mut scratch = zeros::<i128>(int(work)?)?;
    let params = &[
        "coeffs",
        "coeffs_len",
        "init",
        "init_len",
        "n",
        "work",
        "work_len",
        "out",
    ];
    allow_threads(module, params, move || {
        ricemath_sequences::linear_recurrence_nth(&coeffs, &init, n, &mut scratch)
    })?
    .into_py_any(module.py())
}

/// Term `n` of a linear recurrence modulo `p`.
#[pyfunction]
#[pyo3(pass_module)]
fn linear_recurrence_nth_mod(
    module: &Bound<'_, PyModule>,
    coeffs: &Bound<'_, PyAny>,
    init: &Bound<'_, PyAny>,
    n: &Bound<'_, PyAny>,
    p: &Bound<'_, PyAny>,
    work: &Bound<'_, PyAny>,
) -> PyResult<Py<PyAny>> {
    let coeffs = sequence::<u64>(coeffs)?;
    let init = sequence::<u64>(init)?;
    let n: u64 = int(n)?;
    let p: u64 = int(p)?;
    let mut scratch = zeros::<u64>(int(work)?)?;
    let params = &[
        "coeffs",
        "coeffs_len",
        "init",
        "init_len",
        "n",
        "p",
        "work",
        "work_len",
        "out",
    ];
    allow_threads(module, params, move || {
        ricemath_sequences::linear_recurrence_nth_mod(&coeffs, &init, n, p, &mut scratch)
    })?
    .into_py_any(module.py())
}

/// Module initialisation: exports the exception classes and the test hooks.
#[cfg_attr(not(feature = "free-threaded"), pymodule(name = "_native_pyo3"))]
#[cfg_attr(
    feature = "free-threaded",
    pymodule(name = "_native_pyo3", gil_used = false)
)]
fn native_pyo3(m: &Bound<'_, PyModule>) -> PyResult<()> {
    add_classes(m)?;
    m.add("__version__", ricemath_sequences::VERSION)?;
    for function in [
        wrap_pyfunction!(totient, m)?,
        wrap_pyfunction!(mobius, m)?,
        wrap_pyfunction!(divisor_count, m)?,
        wrap_pyfunction!(divisor_sigma, m)?,
        wrap_pyfunction!(omega, m)?,
        wrap_pyfunction!(big_omega, m)?,
        wrap_pyfunction!(berlekamp_massey, m)?,
        wrap_pyfunction!(binomial, m)?,
        wrap_pyfunction!(catalan, m)?,
        wrap_pyfunction!(bell, m)?,
        wrap_pyfunction!(stirling2, m)?,
        wrap_pyfunction!(stirling1, m)?,
        wrap_pyfunction!(factorial, m)?,
        wrap_pyfunction!(double_factorial, m)?,
        wrap_pyfunction!(subfactorial, m)?,
        wrap_pyfunction!(polygonal, m)?,
        wrap_pyfunction!(pyramidal, m)?,
        wrap_pyfunction!(polygonal_index, m)?,
        wrap_pyfunction!(euler_transform, m)?,
        wrap_pyfunction!(inverse_euler_transform, m)?,
        wrap_pyfunction!(fibonacci, m)?,
        wrap_pyfunction!(lucas, m)?,
        wrap_pyfunction!(fibonacci_into, m)?,
        wrap_pyfunction!(fibonacci_index, m)?,
        wrap_pyfunction!(guess_linear_recurrence, m)?,
        wrap_pyfunction!(linear_recurrence_nth, m)?,
        wrap_pyfunction!(linear_recurrence_nth_mod, m)?,
        wrap_pyfunction!(partitions_into, m)?,
        wrap_pyfunction!(distinct_partitions_into, m)?,
        wrap_pyfunction!(is_prime, m)?,
        wrap_pyfunction!(is_prime_u128, m)?,
        wrap_pyfunction!(factor, m)?,
        wrap_pyfunction!(factor_u128, m)?,
        wrap_pyfunction!(radical, m)?,
        wrap_pyfunction!(abc_quality, m)?,
        wrap_pyfunction!(next_prime, m)?,
        wrap_pyfunction!(prev_prime, m)?,
        wrap_pyfunction!(primes_into, m)?,
        wrap_pyfunction!(nth_prime, m)?,
        wrap_pyfunction!(binomial_transform, m)?,
        wrap_pyfunction!(inverse_binomial_transform, m)?,
        wrap_pyfunction!(mobius_transform, m)?,
        wrap_pyfunction!(inverse_mobius_transform, m)?,
    ] {
        m.add_function(function)?;
    }
    m.add_function(wrap_pyfunction!(raise_core_error, m)?)?;
    m.add_function(wrap_pyfunction!(raise_status, m)?)?;
    Ok(())
}
