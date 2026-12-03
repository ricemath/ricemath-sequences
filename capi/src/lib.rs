//! Stateless C boundary for exact integer sequences.
#![cfg_attr(not(feature = "std"), no_std)]
use core::ffi::c_char;
use ricemath_sequences::Error;
#[cfg(all(not(feature = "std"), target_os = "none"))]
#[panic_handler]
fn panic_handler(_: &core::panic::PanicInfo<'_>) -> ! {
    loop {
        core::hint::spin_loop();
    }
}
/// Success.
pub const RM_SEQUENCES_OK: i32 = 0;
/// A core `Error::InvalidInput`.
pub const RM_SEQUENCES_INVALID_INPUT: i32 = 1;
/// A core `Error::Overflow`.
pub const RM_SEQUENCES_OVERFLOW: i32 = 2;
/// A core `Error::NoValue`.
pub const RM_SEQUENCES_NO_VALUE: i32 = 3;
/// A required pointer is null.
pub const RM_SEQUENCES_NULL_POINTER: i32 = 4;
/// An internal panic was caught.
pub const RM_SEQUENCES_PANIC: i32 = 5;
/// An unknown core error.
pub const RM_SEQUENCES_UNKNOWN_ERROR: i32 = 6;
/// The expected integer is set.
pub const RM_SEQUENCES_DETAIL_EXPECTED: u32 = 1;
/// The found integer is set.
pub const RM_SEQUENCES_DETAIL_FOUND: u32 = 2;
/// The index is set.
pub const RM_SEQUENCES_DETAIL_INDEX: u32 = 4;
/// The expected floating value is set.
pub const RM_SEQUENCES_DETAIL_EXPECTED_VALUE: u32 = 8;
/// The found floating value is set.
pub const RM_SEQUENCES_DETAIL_FOUND_VALUE: u32 = 16;
/// Caller-owned error detail; unset fields and all success fields are zero.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct RmSequencesErrorDetail {
    /// Full encoded return code.
    pub code: i32,
    /// Bit mask of populated numeric fields.
    pub set: u32,
    /// Expected integer, when set.
    pub expected: u64,
    /// Found integer, when set.
    pub found: u64,
    /// Index, when set.
    pub index: u64,
    /// Expected floating value, when set.
    pub expected_value: f64,
    /// Found floating value, when set.
    pub found_value: f64,
    /// Zero-terminated UTF-8 argument name.
    pub field: [c_char; 32],
    /// Zero-terminated UTF-8 explanation.
    pub reason: [c_char; 128],
}
/// A stateless description of a core or boundary error.
#[derive(Clone, Copy, Debug)]
pub struct Fault {
    code: i32,
    field: &'static str,
    reason: &'static str,
}
fn positioned(kind: i32, position: Option<usize>) -> i32 {
    position
        .and_then(|p| i32::try_from(p).ok())
        .and_then(|p| p.checked_add(1))
        .and_then(|p| p.checked_mul(256))
        .and_then(|p| p.checked_add(kind))
        .unwrap_or(kind)
}
/// Encodes an error kind and the position matched through core parameter aliases.
#[must_use]
pub fn error_code(e: &Error, params: &[&[&str]]) -> i32 {
    let (kind, name) = match e {
        Error::InvalidInput { name, .. } => (RM_SEQUENCES_INVALID_INPUT, Some(*name)),
        Error::Overflow { .. } => (RM_SEQUENCES_OVERFLOW, None),
        Error::NoValue { .. } => (RM_SEQUENCES_NO_VALUE, None),
        _ => (RM_SEQUENCES_UNKNOWN_ERROR, None),
    };
    positioned(
        kind,
        name.and_then(|name| params.iter().position(|names| names.contains(&name))),
    )
}
/// Describes a core error without allocating or storing state.
#[must_use]
pub fn fault_of(e: &Error, params: &[&[&str]]) -> Fault {
    let (field, reason) = match *e {
        Error::InvalidInput { name, reason } => (name, reason),
        Error::Overflow { reason } | Error::NoValue { reason } => ("", reason),
        _ => ("", "the library returned an unknown error"),
    };
    Fault {
        code: error_code(e, params),
        field,
        reason,
    }
}
fn text<const N: usize>(value: &str) -> [c_char; N] {
    let mut out = [0; N];
    let mut end = value.len().min(N.saturating_sub(1));
    while !value.is_char_boundary(end) {
        end -= 1;
    }
    for (slot, byte) in out.iter_mut().zip(value.bytes().take(end)) {
        *slot = c_char::from_ne_bytes([byte]);
    }
    out
}
impl Fault {
    /// Builds a complete detail; the current core variants contain no numeric fields.
    #[must_use]
    pub fn detail(&self) -> RmSequencesErrorDetail {
        RmSequencesErrorDetail {
            code: self.code,
            set: 0,
            expected: 0,
            found: 0,
            index: 0,
            expected_value: 0.0,
            found_value: 0.0,
            field: text(self.field),
            reason: text(self.reason),
        }
    }
}
fn run<T>(
    nulls: &[Option<&'static str>],
    params: &[&[&str]],
    call: impl FnOnce() -> Result<T, Error> + core::panic::UnwindSafe,
) -> Result<T, Fault> {
    if let Some((position, field)) = nulls
        .iter()
        .enumerate()
        .find_map(|(p, name)| name.map(|name| (p, name)))
    {
        return Err(Fault {
            code: positioned(RM_SEQUENCES_NULL_POINTER, Some(position)),
            field,
            reason: "the pointer is null",
        });
    }
    #[cfg(feature = "std")]
    let result = std::panic::catch_unwind(call).map_err(|_| Fault {
        code: RM_SEQUENCES_PANIC,
        field: "",
        reason: "the library had an internal error",
    })?;
    #[cfg(not(feature = "std"))]
    let result = call();
    result.map_err(|e| fault_of(&e, params))
}
unsafe fn put<T>(out: *mut T, result: Result<T, Error>) -> Result<(), Error> {
    let value = result?;
    // SAFETY: The exported function checked null and its caller promises writable storage.
    unsafe { out.write(value) };
    Ok(())
}
unsafe fn finish(result: Result<(), Fault>, detail: *mut RmSequencesErrorDetail) -> i32 {
    let fault = result.err().unwrap_or(Fault {
        code: 0,
        field: "",
        reason: "",
    });
    if !detail.is_null() {
        // SAFETY: The caller promises valid writable storage for a non-null detail pointer.
        unsafe { detail.write(fault.detail()) };
    }
    fault.code
}
macro_rules! abi {
    (u64) => { u64 };
    (u64_out) => { *mut u64 };
}
#[rustfmt::skip]
macro_rules! null {
    ($p:ident, u64) => { None };
    ($p:ident, u64_out) => { $p.is_null().then_some(stringify!($p)) };
}
#[rustfmt::skip]
macro_rules! names {
    ($p:ident, u64) => { &[stringify!($p)] };
    ($p:ident, u64_out) => { &[stringify!($p)] };
}
macro_rules! export {
    ($doc:literal, $name:ident, ($($p:ident: $kind:ident),*), $body:expr) => {
        #[doc = $doc]
        ///
        /// # Safety
        /// Non-null pointers must be aligned, valid for their parameter types and writable
        /// for outputs. Output and detail storage must not overlap or be accessed concurrently.
        /// The optional detail pointer may be null.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name($($p: abi!($kind),)* detail: *mut RmSequencesErrorDetail) -> i32 {
            let result = run(&[$(null!($p, $kind)),*], &[$(names!($p, $kind)),*], || $body);
            // SAFETY: The caller supplies writable detail storage or null, as documented.
            unsafe { finish(result, detail) }
        }
    };
}
/// Extracts the error kind from an encoded return code.
#[unsafe(no_mangle)]
pub extern "C" fn rm_sequences_error_kind(code: i32) -> i32 {
    code & 255
}
/// Returns a static zero-terminated name for an error kind.
#[unsafe(no_mangle)]
pub extern "C" fn rm_sequences_error_kind_name(code: i32) -> *const c_char {
    match rm_sequences_error_kind(code) {
        RM_SEQUENCES_OK => c"ok",
        RM_SEQUENCES_INVALID_INPUT => c"invalid_input",
        RM_SEQUENCES_OVERFLOW => c"overflow",
        RM_SEQUENCES_NO_VALUE => c"no_value",
        RM_SEQUENCES_NULL_POINTER => c"null_pointer",
        RM_SEQUENCES_PANIC => c"panic",
        RM_SEQUENCES_UNKNOWN_ERROR => c"unknown_error",
        _ => c"unknown",
    }
    .as_ptr()
}
static VERSION: [u8; ricemath_sequences::VERSION.len() + 1] = {
    let mut out = [0; ricemath_sequences::VERSION.len() + 1];
    let mut source = ricemath_sequences::VERSION.as_bytes();
    let mut target: &mut [u8] = &mut out;
    while let (Some((byte, rest)), Some((slot, tail))) =
        (source.split_first(), target.split_first_mut())
    {
        *slot = *byte;
        source = rest;
        target = tail;
    }
    out
};
/// Returns the static zero-terminated core crate version.
#[unsafe(no_mangle)]
pub extern "C" fn rm_sequences_version() -> *const c_char {
    VERSION.as_ptr().cast()
}
export!("Euler totient of a positive integer n, in integer counts.", rm_sequences_totient, (n: u64, out: u64_out), {
    // SAFETY: run checked out for null; the caller promises writable output storage.
    unsafe { put(out, ricemath_sequences::totient(n)) }
});
#[cfg(test)]
mod tests {
    use super::*;
    use core::{
        ffi::CStr,
        mem::{offset_of, size_of},
        ptr,
    };
    fn text(bytes: &[c_char]) -> &str {
        assert!(bytes.contains(&0));
        // SAFETY: The slice contains a terminator and remains live for the returned borrow.
        unsafe { CStr::from_ptr(bytes.as_ptr()) }.to_str().unwrap()
    }
    #[test]
    fn kinds_aliases_and_version_are_stateless() {
        for (kind, name) in [
            c"ok",
            c"invalid_input",
            c"overflow",
            c"no_value",
            c"null_pointer",
            c"panic",
            c"unknown_error",
            c"unknown",
        ]
        .iter()
        .enumerate()
        {
            let code = i32::try_from(kind).unwrap() + 512;
            assert_eq!(rm_sequences_error_kind(code), i32::try_from(kind).unwrap());
            assert_eq!(
                // SAFETY: The function returns a static terminated string.
                unsafe { CStr::from_ptr(rm_sequences_error_kind_name(code)) },
                *name
            );
        }
        assert_eq!(
            // SAFETY: The version function returns a static terminated string.
            unsafe { CStr::from_ptr(rm_sequences_version()) }
                .to_str()
                .unwrap(),
            ricemath_sequences::VERSION
        );
        let invalid = Error::InvalidInput {
            name: "alias",
            reason: "bad",
        };
        assert_eq!(error_code(&invalid, &[&[], &["n", "alias"]]), 513);
        assert_eq!(error_code(&invalid, &[]), 1);
        assert_eq!(error_code(&Error::Overflow { reason: "large" }, &[]), 2);
        assert_eq!(error_code(&Error::NoValue { reason: "absent" }, &[]), 3);
        assert_eq!(
            super::text::<4>("éé"),
            [
                c_char::from_ne_bytes([0xc3]),
                c_char::from_ne_bytes([0xa9]),
                0,
                0
            ]
        );
        let long = "é".repeat(80);
        assert_eq!(text(&super::text::<32>(&long)).len(), 30);
        assert_eq!(text(&super::text::<128>(&long)).len(), 126);
    }
    #[test]
    fn first_null_precedes_core_call() {
        let result: Result<(), Fault> = run(&[Some("first"), Some("second")], &[], || {
            panic!("must not run")
        });
        let detail = result.unwrap_err().detail();
        assert_eq!(detail.code, 260);
        assert_eq!(text(&detail.field), "first");
    }
    #[cfg(feature = "std")]
    #[test]
    fn panic_becomes_stateless_fault() {
        let result: Result<(), Fault> = run(&[], &[], || panic!("test panic"));
        let detail = result.unwrap_err().detail();
        assert_eq!(detail.code, 5);
        assert_eq!(text(&detail.field), "");
        assert_eq!(text(&detail.reason), "the library had an internal error");
    }
    #[test]
    fn totient_matches_fixture_inputs_and_core_bits() {
        for line in include_str!("../../tests/fixtures/values.tsv").lines() {
            let mut cells = line.split('\t');
            if cells.next() != Some("totient") {
                continue;
            }
            let n: u64 = cells.next().unwrap().parse().unwrap();
            if n == 0 {
                continue;
            }
            let mut out = 0;
            let mut detail = fault_of(&Error::Overflow { reason: "old" }, &[]).detail();
            assert_eq!(
                // SAFETY: Both pointers refer to writable values of the required types.
                unsafe { rm_sequences_totient(n, &raw mut out, &raw mut detail) },
                0
            );
            assert_eq!(
                out.to_ne_bytes(),
                ricemath_sequences::totient(n).unwrap().to_ne_bytes()
            );
            assert_eq!(detail.code, 0);
            assert_eq!(detail.set, 0);
            assert_eq!(detail.expected, 0);
            assert_eq!(detail.found, 0);
            assert_eq!(detail.index, 0);
            assert_eq!(detail.expected_value.to_bits(), 0);
            assert_eq!(detail.found_value.to_bits(), 0);
            assert_eq!(detail.field, [0; 32]);
            assert_eq!(detail.reason, [0; 128]);
        }
    }
    #[test]
    fn errors_preserve_output_and_null_detail_preserves_code() {
        let mut out = 123;
        let mut detail = fault_of(&Error::Overflow { reason: "old" }, &[]).detail();
        // SAFETY: The output and detail are valid writable objects.
        let code = unsafe { rm_sequences_totient(0, &raw mut out, &raw mut detail) };
        assert_eq!(code, RM_SEQUENCES_INVALID_INPUT + 256);
        assert_eq!(detail.code, code);
        assert_eq!(text(&detail.field), "n");
        assert_eq!(text(&detail.reason), "must be positive");
        assert_eq!(out, 123);
        assert_eq!(
            // SAFETY: The output is writable and a null detail is permitted.
            unsafe { rm_sequences_totient(0, &raw mut out, ptr::null_mut()) },
            code
        );
        assert_eq!(out, 123);
        // SAFETY: Null output is checked before dereference; detail is writable.
        let null_code = unsafe { rm_sequences_totient(0, ptr::null_mut(), &raw mut detail) };
        assert_eq!(null_code, RM_SEQUENCES_NULL_POINTER + 512);
        assert_eq!(text(&detail.field), "out");
        assert_eq!(text(&detail.reason), "the pointer is null");
        assert_eq!(
            // SAFETY: Null output and null detail are checked before dereference.
            unsafe { rm_sequences_totient(1, ptr::null_mut(), ptr::null_mut()) },
            null_code
        );
    }
    #[test]
    fn detail_has_c_layout() {
        assert_eq!(size_of::<RmSequencesErrorDetail>(), 208);
        assert_eq!(
            [
                offset_of!(RmSequencesErrorDetail, code),
                offset_of!(RmSequencesErrorDetail, set),
                offset_of!(RmSequencesErrorDetail, expected),
                offset_of!(RmSequencesErrorDetail, found),
                offset_of!(RmSequencesErrorDetail, index),
                offset_of!(RmSequencesErrorDetail, expected_value),
                offset_of!(RmSequencesErrorDetail, found_value),
                offset_of!(RmSequencesErrorDetail, field),
                offset_of!(RmSequencesErrorDetail, reason)
            ],
            [0, 4, 8, 16, 24, 32, 40, 48, 80]
        );
    }
}
