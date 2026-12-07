//! The pyo3 extension module `pyrmsequences._native_pyo3`.
//!
//! This row adds the exception classes only. Each class has the name, the bases, the
//! fields and the status number of the class in `python/pyrmsequences/_errors.py`, and
//! each core [`Error`] raises the class that the ctypes layer raises for the same C status.

use pyo3::exceptions::PyException;
use pyo3::prelude::*;
use pyo3::types::{PyBytes, PyDict, PyTuple};
use ricemath_sequences::Error;

/// One exception class: name, base class names and docstring.
type ClassSpec = (&'static str, &'static [&'static str], &'static str);

/// The classes, in the order and with the bases and docstrings of
/// `python/pyrmsequences/_errors.py`. A base name is a class of this module or a builtin.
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

/// Module initialisation: exports the exception classes and the test hooks.
#[pymodule(name = "_native_pyo3")]
fn native_pyo3(m: &Bound<'_, PyModule>) -> PyResult<()> {
    add_classes(m)?;
    m.add_function(wrap_pyfunction!(raise_core_error, m)?)?;
    m.add_function(wrap_pyfunction!(raise_status, m)?)?;
    Ok(())
}
