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
    fault_of(e, params).code
}
/// Describes a core error without allocating or storing state.
#[must_use]
pub fn fault_of(e: &Error, params: &[&[&str]]) -> Fault {
    let (kind, field, reason) = match *e {
        Error::InvalidInput { name, reason } => (RM_SEQUENCES_INVALID_INPUT, name, reason),
        Error::Overflow { reason } => (RM_SEQUENCES_OVERFLOW, "", reason),
        Error::NoValue { reason } => (RM_SEQUENCES_NO_VALUE, "", reason),
        _ => (
            RM_SEQUENCES_UNKNOWN_ERROR,
            "",
            "the library returned an unknown error",
        ),
    };
    let position = params
        .iter()
        .position(|names| !field.is_empty() && names.contains(&field));
    Fault {
        code: positioned(kind, position),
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
/// C argument rules: `f64` is `double`; integers retain their width (`u64` is
/// `uint64_t`, `i64` is `int64_t`, `usize` is `size_t`, `u32` is `uint32_t`,
/// and `i8` is `int8_t`). Generic unsigned results use `uint64_t`.
/// A `bool` is `int32_t` zero or one. A slice is a pointer and a `size_t` length;
/// even an empty slice requires a non-null pointer. A result struct is a
/// `#[repr(C)]` mirror with `From` of the core struct. An `Option` uses a value
/// and an `int32_t` flag. A `Vec` uses a caller buffer, capacity and written count.
/// A callback is a C function pointer with `void *ctx`; a fieldless enum is an
/// `int32_t` code. Outputs come last, followed by the optional detail pointer.
macro_rules! abi {
    (u64) => { u64 };
    (u64_out) => { *mut u64 };
    (i8_out) => { *mut i8 };
    (u32_out) => { *mut u32 };
    (u32_buf) => { *mut u32 };
    (f64_out) => { *mut f64 };
    (usize_out) => { *mut usize };
    (u32) => { u32 };
    (usize) => { usize };
    (u64_in) => { *const u64 };
    (u64_buf) => { *mut u64 };
    (u128) => { u128 };
    (u128_out) => { *mut u128 };
    (u128_buf) => { *mut u128 };
    (i128_in) => { *const i128 };
    (i128_out) => { *mut i128 };
    (i128_buf) => { *mut i128 };
    (i32_out) => { *mut i32 };
}
#[rustfmt::skip]
macro_rules! null {
    ($p:ident, u64) => { None };
    ($p:ident, u32) => { None };
    ($p:ident, usize) => { None };
    ($p:ident, u128) => { None };
    ($p:ident, $kind:ident) => { $p.is_null().then_some(stringify!($p)) };
}
#[rustfmt::skip]
macro_rules! names {
    ($p:ident, $kind:ident) => { &[stringify!($p)] };
}
macro_rules! export {
    ($doc:literal, $name:ident, ($($p:ident: $kind:ident),*), $body:expr) => {
        #[doc = $doc]
        ///
        /// # Safety
        /// Non-null pointers must be aligned, valid for their parameter types and writable
        /// for outputs. Slice pointers must cover their lengths, with byte sizes at most
        /// `isize::MAX`. Mutable buffers, outputs and detail must not overlap each other
        /// or input slices. Storage must not be accessed concurrently during this call.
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
export!("Moebius sign of a positive integer.", rm_sequences_mobius, (n: u64, out: i8_out), {
    // SAFETY: run checked out for null; the caller promises writable output storage.
    unsafe { put(out, ricemath_sequences::mobius(n)) }
});
export!("Number of positive divisors.", rm_sequences_divisor_count, (n: u64, out: u64_out), {
    // SAFETY: run checked out for null; the caller promises writable output storage.
    unsafe { put(out, ricemath_sequences::divisor_count(n)) }
});
export!("Sum of k-th powers of positive divisors, checked in u64.", rm_sequences_divisor_sigma, (k: u32, n: u64, out: u64_out), {
    // SAFETY: run checked out for null; the caller promises writable output storage.
    unsafe { put(out, ricemath_sequences::divisor_sigma(k, n)) }
});
export!("Number of distinct prime factors.", rm_sequences_omega, (n: u64, out: u32_out), {
    // SAFETY: run checked out for null; the caller promises writable output storage.
    unsafe { put(out, ricemath_sequences::omega(n)) }
});
export!("Number of prime factors with multiplicity.", rm_sequences_big_omega, (n: u64, out: u32_out), {
    // SAFETY: run checked out for null; the caller promises writable output storage.
    unsafe { put(out, ricemath_sequences::big_omega(n)) }
});
export!("Binomial coefficient, checked in u64.", rm_sequences_binomial, (n: u64, k: u64, out: u64_out), {
    // SAFETY: run checked out for null; the caller promises writable output storage.
    unsafe { put(out, ricemath_sequences::binomial(n, k)) }
});
export!("Catalan number, checked in u64.", rm_sequences_catalan, (n: u32, out: u64_out), {
    // SAFETY: run checked out for null; the caller promises writable output storage.
    unsafe { put(out, ricemath_sequences::catalan(n)) }
});
export!("Bell number, checked in u64.", rm_sequences_bell, (n: u32, out: u64_out), {
    // SAFETY: run checked out for null; the caller promises writable output storage.
    unsafe { put(out, ricemath_sequences::bell(n)) }
});
export!("Stirling number of the second kind, checked in u64.", rm_sequences_stirling2, (n: u32, k: u32, out: u64_out), {
    // SAFETY: run checked out for null; the caller promises writable output storage.
    unsafe { put(out, ricemath_sequences::stirling2(n, k)) }
});
export!("Unsigned Stirling number of the first kind, checked in u64.", rm_sequences_stirling1, (n: u32, k: u32, out: u64_out), {
    // SAFETY: run checked out for null; the caller promises writable output storage.
    unsafe { put(out, ricemath_sequences::stirling1(n, k)) }
});
export!("Shortest recurrence over GF(p); writes coefficients to out and its length to written.", rm_sequences_berlekamp_massey,
    (seq: u64_in, seq_len: usize, p: u64, out: u64_buf, out_len: usize,
     work: u64_buf, work_len: usize, written: usize_out), {
    // SAFETY: run checked seq; the caller supplies a valid input slice of seq_len entries.
    let seq = unsafe { core::slice::from_raw_parts(seq, seq_len) };
    // SAFETY: run checked out; the caller supplies disjoint writable storage of out_len entries.
    let out = unsafe { core::slice::from_raw_parts_mut(out, out_len) };
    // SAFETY: run checked work; the caller supplies disjoint writable storage of work_len entries.
    let work = unsafe { core::slice::from_raw_parts_mut(work, work_len) };
    let result = ricemath_sequences::berlekamp_massey(seq, p, out, work);
    // SAFETY: run checked written; the caller supplies writable storage separate from the slices.
    unsafe { put(written, result) }
});
unsafe fn put_option<T: Default>(
    out: *mut T,
    found: *mut i32,
    result: Result<Option<T>, Error>,
) -> Result<(), Error> {
    let value = result?;
    let flag = i32::from(value.is_some());
    // SAFETY: The exported function checked out for null and its caller promises writable storage.
    unsafe { out.write(value.unwrap_or_default()) };
    // SAFETY: The exported function checked found for null and its caller promises writable storage.
    unsafe { found.write(flag) };
    Ok(())
}
export!("Factorial, checked in u64.", rm_sequences_factorial, (n: u32, out: u64_out), {
    // SAFETY: run checked out for null; the caller promises writable output storage.
    unsafe { put(out, ricemath_sequences::factorial::<u64>(n)) }
});
export!("Double factorial, checked in u64.", rm_sequences_double_factorial, (n: u32, out: u64_out), {
    // SAFETY: run checked out for null; the caller promises writable output storage.
    unsafe { put(out, ricemath_sequences::double_factorial::<u64>(n)) }
});
export!("Subfactorial, checked in u64.", rm_sequences_subfactorial, (n: u32, out: u64_out), {
    // SAFETY: run checked out for null; the caller promises writable output storage.
    unsafe { put(out, ricemath_sequences::subfactorial::<u64>(n)) }
});
export!("The n-th s-gonal number, checked in u64.", rm_sequences_polygonal, (s: u32, n: u64, out: u64_out), {
    // SAFETY: run checked out for null; the caller promises writable output storage.
    unsafe { put(out, ricemath_sequences::polygonal::<u64>(s, n)) }
});
export!("The n-th s-gonal pyramidal number, checked in u64.", rm_sequences_pyramidal, (s: u32, n: u64, out: u64_out), {
    // SAFETY: run checked out for null; the caller promises writable output storage.
    unsafe { put(out, ricemath_sequences::pyramidal::<u64>(s, n)) }
});
export!("Index of x among s-gonal numbers; found is 1 with the index in out, else 0 and out is 0.", rm_sequences_polygonal_index, (s: u32, x: u64, out: u64_out, found: i32_out), {
    // SAFETY: run checked out and found; the caller promises separate writable storage.
    unsafe { put_option(out, found, ricemath_sequences::polygonal_index(s, x)) }
});
export!("Euler transform of a; writes `a.len()` values to `out`.", rm_sequences_euler_transform,
    (a: i128_in, a_len: usize, out: i128_buf, out_len: usize, work: i128_buf, work_len: usize), {
    // SAFETY: run checked a; the caller supplies a valid input slice of a_len entries.
    let a = unsafe { core::slice::from_raw_parts(a, a_len) };
    // SAFETY: run checked out; the caller supplies disjoint writable storage of out_len entries.
    let out = unsafe { core::slice::from_raw_parts_mut(out, out_len) };
    // SAFETY: run checked work; the caller supplies disjoint writable storage of work_len entries.
    let work = unsafe { core::slice::from_raw_parts_mut(work, work_len) };
    ricemath_sequences::euler_transform(a, out, work)
});
export!("Inverse Euler transform of b; writes `b.len()` values to `out`.", rm_sequences_inverse_euler_transform,
    (b: i128_in, b_len: usize, out: i128_buf, out_len: usize, work: i128_buf, work_len: usize), {
    // SAFETY: run checked b; the caller supplies a valid input slice of b_len entries.
    let b = unsafe { core::slice::from_raw_parts(b, b_len) };
    // SAFETY: run checked out; the caller supplies disjoint writable storage of out_len entries.
    let out = unsafe { core::slice::from_raw_parts_mut(out, out_len) };
    // SAFETY: run checked work; the caller supplies disjoint writable storage of work_len entries.
    let work = unsafe { core::slice::from_raw_parts_mut(work, work_len) };
    ricemath_sequences::inverse_euler_transform(b, out, work)
});
export!("Fibonacci number, checked in u64.", rm_sequences_fibonacci, (n: u32, out: u64_out), {
    // SAFETY: run checked out for null; the caller promises writable output storage.
    unsafe { put(out, ricemath_sequences::fibonacci::<u64>(n)) }
});
export!("Lucas number, checked in u64.", rm_sequences_lucas, (n: u32, out: u64_out), {
    // SAFETY: run checked out for null; the caller promises writable output storage.
    unsafe { put(out, ricemath_sequences::lucas::<u64>(n)) }
});
export!("Fills `out` with the first `out_len` Fibonacci numbers.", rm_sequences_fibonacci_into, (out: u64_buf, out_len: usize), {
    // SAFETY: run checked out; the caller supplies writable storage of out_len entries.
    let out = unsafe { core::slice::from_raw_parts_mut(out, out_len) };
    ricemath_sequences::fibonacci_into::<u64>(out)
});
export!("Index of x among Fibonacci numbers; found is 1 with the index in out, else 0 and out is 0.", rm_sequences_fibonacci_index, (x: u128, out: u32_out, found: i32_out), {
    // SAFETY: run checked out and found; the caller promises separate writable storage.
    unsafe { put_option(out, found, Ok(ricemath_sequences::fibonacci_index(x))) }
});
export!("Shortest integer linear recurrence; found is 1 with its length in written, else 0 and written is 0.", rm_sequences_guess_linear_recurrence,
    (seq: i128_in, seq_len: usize, out: i128_buf, out_len: usize, work: u64_buf, work_len: usize,
     written: usize_out, found: i32_out), {
    // SAFETY: run checked seq; the caller supplies a valid input slice of seq_len entries.
    let seq = unsafe { core::slice::from_raw_parts(seq, seq_len) };
    // SAFETY: run checked out; the caller supplies disjoint writable storage of out_len entries.
    let out = unsafe { core::slice::from_raw_parts_mut(out, out_len) };
    // SAFETY: run checked work; the caller supplies disjoint writable storage of work_len entries.
    let work = unsafe { core::slice::from_raw_parts_mut(work, work_len) };
    let result = ricemath_sequences::guess_linear_recurrence(seq, out, work);
    // SAFETY: run checked written and found; the caller supplies separate writable storage.
    unsafe { put_option(written, found, result) }
});
export!("Term of a linear recurrence, checked in i128.", rm_sequences_linear_recurrence_nth,
    (coeffs: i128_in, coeffs_len: usize, init: i128_in, init_len: usize, n: u64, work: i128_buf, work_len: usize, out: i128_out), {
    // SAFETY: run checked coeffs; the caller supplies a valid input slice of coeffs_len entries.
    let coeffs = unsafe { core::slice::from_raw_parts(coeffs, coeffs_len) };
    // SAFETY: run checked init; the caller supplies a valid input slice of init_len entries.
    let init = unsafe { core::slice::from_raw_parts(init, init_len) };
    // SAFETY: run checked work; the caller supplies separate writable storage of work_len entries.
    let work = unsafe { core::slice::from_raw_parts_mut(work, work_len) };
    let result = ricemath_sequences::linear_recurrence_nth(coeffs, init, n, work);
    // SAFETY: run checked out; the caller supplies writable output storage separate from the slices.
    unsafe { put(out, result) }
});
export!("Term of a linear recurrence modulo p.", rm_sequences_linear_recurrence_nth_mod,
    (coeffs: u64_in, coeffs_len: usize, init: u64_in, init_len: usize, n: u64, p: u64, work: u64_buf, work_len: usize, out: u64_out), {
    // SAFETY: run checked coeffs; the caller supplies a valid input slice of coeffs_len entries.
    let coeffs = unsafe { core::slice::from_raw_parts(coeffs, coeffs_len) };
    // SAFETY: run checked init; the caller supplies a valid input slice of init_len entries.
    let init = unsafe { core::slice::from_raw_parts(init, init_len) };
    // SAFETY: run checked work; the caller supplies separate writable storage of work_len entries.
    let work = unsafe { core::slice::from_raw_parts_mut(work, work_len) };
    let result = ricemath_sequences::linear_recurrence_nth_mod(coeffs, init, n, p, work);
    // SAFETY: run checked out; the caller supplies writable output storage separate from the slices.
    unsafe { put(out, result) }
});
export!("Fills out with a prefix of partitions.", rm_sequences_partitions_into, (out: u64_buf, out_len: usize), {
    // SAFETY: run checked out; the caller supplies writable storage of out_len entries.
    let out = unsafe { core::slice::from_raw_parts_mut(out, out_len) };
    ricemath_sequences::partitions_into::<u64>(out)
});
export!("Fills out with a prefix of distinct partitions.", rm_sequences_distinct_partitions_into, (out: u64_buf, out_len: usize), {
    // SAFETY: run checked out; the caller supplies writable storage of out_len entries.
    let out = unsafe { core::slice::from_raw_parts_mut(out, out_len) };
    ricemath_sequences::distinct_partitions_into::<u64>(out)
});
export!("Fills out with a prefix of primes.", rm_sequences_primes_into, (out: u64_buf, out_len: usize), {
    // SAFETY: run checked out; the caller supplies writable storage of out_len entries.
    let out = unsafe { core::slice::from_raw_parts_mut(out, out_len) };
    ricemath_sequences::primes_into(out);
    Ok(())
});
export!("Primality as `int32_t` zero or one.", rm_sequences_is_prime, (n: u64, out: i32_out), {
    // SAFETY: run checked out for null; the caller promises writable output storage.
    unsafe { put(out, Ok(i32::from(ricemath_sequences::is_prime(n)))) }
});
export!("Smallest prime strictly greater than n.", rm_sequences_next_prime, (n: u64, out: u64_out), {
    // SAFETY: run checked out for null; the caller promises writable output storage.
    unsafe { put(out, ricemath_sequences::next_prime(n)) }
});
export!("Largest prime strictly less than n.", rm_sequences_prev_prime, (n: u64, out: u64_out), {
    // SAFETY: run checked out for null; the caller promises writable output storage.
    unsafe { put(out, ricemath_sequences::prev_prime(n)) }
});
export!("Prime at the one-based index n.", rm_sequences_nth_prime, (n: u32, out: u64_out), {
    // SAFETY: run checked out for null; the caller promises writable output storage.
    unsafe { put(out, ricemath_sequences::nth_prime(n)) }
});
export!("Binomial transform of a; writes `a_len` values to `out`.", rm_sequences_binomial_transform, (a: i128_in, a_len: usize, out: i128_buf, out_len: usize), {
    // SAFETY: run checked a; the caller supplies a valid input slice of a_len entries.
    let a = unsafe { core::slice::from_raw_parts(a, a_len) };
    // SAFETY: run checked out; the caller supplies separate writable storage of out_len entries.
    let out = unsafe { core::slice::from_raw_parts_mut(out, out_len) };
    ricemath_sequences::binomial_transform(a, out)
});
export!("Inverse binomial transform of a; writes `a_len` values to `out`.", rm_sequences_inverse_binomial_transform, (a: i128_in, a_len: usize, out: i128_buf, out_len: usize), {
    // SAFETY: run checked a; the caller supplies a valid input slice of a_len entries.
    let a = unsafe { core::slice::from_raw_parts(a, a_len) };
    // SAFETY: run checked out; the caller supplies separate writable storage of out_len entries.
    let out = unsafe { core::slice::from_raw_parts_mut(out, out_len) };
    ricemath_sequences::inverse_binomial_transform(a, out)
});
export!("Mobius transform of a; writes `a_len` values to `out`.", rm_sequences_mobius_transform, (a: i128_in, a_len: usize, out: i128_buf, out_len: usize), {
    // SAFETY: run checked a; the caller supplies a valid input slice of a_len entries.
    let a = unsafe { core::slice::from_raw_parts(a, a_len) };
    // SAFETY: run checked out; the caller supplies separate writable storage of out_len entries.
    let out = unsafe { core::slice::from_raw_parts_mut(out, out_len) };
    ricemath_sequences::mobius_transform(a, out)
});
export!("Inverse mobius transform of a; writes `a_len` values to `out`.", rm_sequences_inverse_mobius_transform, (a: i128_in, a_len: usize, out: i128_buf, out_len: usize), {
    // SAFETY: run checked a; the caller supplies a valid input slice of a_len entries.
    let a = unsafe { core::slice::from_raw_parts(a, a_len) };
    // SAFETY: run checked out; the caller supplies separate writable storage of out_len entries.
    let out = unsafe { core::slice::from_raw_parts_mut(out, out_len) };
    ricemath_sequences::inverse_mobius_transform(a, out)
});
export!("Motzkin number, checked in u64.", rm_sequences_motzkin, (n: u32, out: u64_out), {
    // SAFETY: run checked out for null; the caller promises writable output storage.
    unsafe { put(out, ricemath_sequences::combinatorial::motzkin::<u64>(n)) }
});
export!("Motzkin number, checked in u128.", rm_sequences_motzkin_u128, (n: u32, out: u128_out), {
    // SAFETY: run checked out for null; the caller promises writable output storage.
    unsafe { put(out, ricemath_sequences::combinatorial::motzkin::<u128>(n)) }
});
export!("Large Schroeder number, checked in u64.", rm_sequences_schroeder_large, (n: u32, out: u64_out), {
    // SAFETY: run checked out for null; the caller promises writable output storage.
    unsafe { put(out, ricemath_sequences::combinatorial::schroeder_large::<u64>(n)) }
});
export!("Large Schroeder number, checked in u128.", rm_sequences_schroeder_large_u128, (n: u32, out: u128_out), {
    // SAFETY: run checked out for null; the caller promises writable output storage.
    unsafe { put(out, ricemath_sequences::combinatorial::schroeder_large::<u128>(n)) }
});
export!("Small Schroeder number, checked in u64.", rm_sequences_schroeder_small, (n: u32, out: u64_out), {
    // SAFETY: run checked out for null; the caller promises writable output storage.
    unsafe { put(out, ricemath_sequences::combinatorial::schroeder_small::<u64>(n)) }
});
export!("Small Schroeder number, checked in u128.", rm_sequences_schroeder_small_u128, (n: u32, out: u128_out), {
    // SAFETY: run checked out for null; the caller promises writable output storage.
    unsafe { put(out, ricemath_sequences::combinatorial::schroeder_small::<u128>(n)) }
});
export!("Zigzag (Euler up/down) number, checked in u64; work holds 2 (n + 1) u128 entries.", rm_sequences_zigzag, (n: u32, work: u128_buf, work_len: usize, out: u64_out), {
    // SAFETY: run checked work; the caller supplies writable storage of work_len entries.
    let work = unsafe { core::slice::from_raw_parts_mut(work, work_len) };
    // SAFETY: run checked out for null; the caller promises writable output storage.
    unsafe { put(out, ricemath_sequences::combinatorial::zigzag::<u64>(n, work)) }
});
export!("Zigzag (Euler up/down) number, checked in u128; work holds 2 (n + 1) u128 entries.", rm_sequences_zigzag_u128, (n: u32, work: u128_buf, work_len: usize, out: u128_out), {
    // SAFETY: run checked work; the caller supplies writable storage of work_len entries.
    let work = unsafe { core::slice::from_raw_parts_mut(work, work_len) };
    // SAFETY: run checked out for null; the caller promises writable output storage.
    unsafe { put(out, ricemath_sequences::combinatorial::zigzag::<u128>(n, work)) }
});
export!("Number of u128 work entries that zigzag needs for index n.", rm_sequences_zigzag_work_len, (n: u32, out: usize_out), {
    // SAFETY: run checked out for null; the caller promises writable output storage.
    unsafe { put(out, Ok(ricemath_sequences::combinatorial::zigzag_work_len(n))) }
});
export!("Bernoulli number B(n) as numerator and denominator; work holds 2 (n + 1) u128 entries.", rm_sequences_bernoulli, (n: u32, work: u128_buf, work_len: usize, numerator: i128_out, denominator: u128_out), {
    // SAFETY: run checked work; the caller supplies writable storage of work_len entries.
    let work = unsafe { core::slice::from_raw_parts_mut(work, work_len) };
    let (num, den) = ricemath_sequences::combinatorial::bernoulli(n, work)?;
    // SAFETY: run checked both outputs for null; the caller promises writable storage.
    unsafe { numerator.write(num) };
    // SAFETY: as above.
    unsafe { denominator.write(den) };
    Ok(())
});
export!("Genocchi number G(n), checked in i128; work holds 2 (n + 1) u128 entries.", rm_sequences_genocchi, (n: u32, work: u128_buf, work_len: usize, out: i128_out), {
    // SAFETY: run checked work; the caller supplies writable storage of work_len entries.
    let work = unsafe { core::slice::from_raw_parts_mut(work, work_len) };
    // SAFETY: run checked out for null; the caller promises writable output storage.
    unsafe { put(out, ricemath_sequences::combinatorial::genocchi(n, work)) }
});
export!("Number of u64 work entries that the prime count needs for x.", rm_sequences_prime_count_work_len, (x: u64, out: usize_out), {
    // SAFETY: run checked out for null; the caller promises writable output storage.
    unsafe { put(out, Ok(ricemath_sequences::primes::prime_count_work_len(x))) }
});
export!("Number of primes at most x; work holds 2 (floor(sqrt(x)) + 1) u64 entries.", rm_sequences_prime_count, (x: u64, work: u64_buf, work_len: usize, out: u64_out), {
    // SAFETY: run checked work; the caller supplies writable storage of work_len entries.
    let work = unsafe { core::slice::from_raw_parts_mut(work, work_len) };
    // SAFETY: run checked out for null; the caller promises writable output storage.
    unsafe { put(out, ricemath_sequences::primes::prime_count(x, work)) }
});
export!("Prime test of an unsigned 128-bit integer: 0 composite (exact), 1 prime (exact), 2 probable prime (Baillie-PSW, no proof).", rm_sequences_is_prime_u128, (n: u128, out: i32_out), {
    let code = match ricemath_sequences::factor::is_prime_u128(n) {
        ricemath_sequences::factor::PrimeTest::Composite => 0,
        ricemath_sequences::factor::PrimeTest::Prime => 1,
        ricemath_sequences::factor::PrimeTest::ProbablePrime => 2,
        _ => return Err(Error::NoValue { reason: "the library returned an unknown prime test result" }),
    };
    // SAFETY: run checked out for null; the caller promises writable output storage.
    unsafe { put(out, Ok(code)) }
});
export!("Prime factors of n >= 1 in ascending order: primes and exponents get `written` entries; capacity is `out_len` (15 is enough).", rm_sequences_factor, (n: u64, primes: u64_buf, exponents: u32_buf, out_len: usize, written: usize_out), {
    let mut pairs = [(0_u64, 0_u32); 16];
    let count = ricemath_sequences::factor::factor(n, &mut pairs)?;
    if out_len < count {
        return Err(Error::InvalidInput { name: "primes", reason: "the buffers are shorter than the number of primes" });
    }
    // SAFETY: run checked both buffers; the caller supplies out_len entries in each.
    let out_p = unsafe { core::slice::from_raw_parts_mut(primes, out_len) };
    // SAFETY: as above.
    let out_e = unsafe { core::slice::from_raw_parts_mut(exponents, out_len) };
    for ((&(p, e), op), oe) in pairs.iter().take(count).zip(out_p.iter_mut()).zip(out_e.iter_mut()) {
        *op = p;
        *oe = e;
    }
    // SAFETY: run checked written for null; the caller promises writable output storage.
    unsafe { put(written, Ok(count)) }
});
export!("Prime factors of a u128 n >= 1 within `max_steps` rho steps; `rest` is the part not split (1 when complete); capacity is `out_len` (40 is enough).", rm_sequences_factor_u128, (n: u128, max_steps: u64, primes: u128_buf, exponents: u32_buf, out_len: usize, written: usize_out, rest: u128_out), {
    let mut pairs = [(0_u128, 0_u32); 40];
    let r = ricemath_sequences::factor::factor_u128(n, max_steps, &mut pairs)?;
    if out_len < r.count {
        return Err(Error::InvalidInput { name: "primes", reason: "the buffers are shorter than the number of primes" });
    }
    // SAFETY: run checked both buffers; the caller supplies out_len entries in each.
    let out_p = unsafe { core::slice::from_raw_parts_mut(primes, out_len) };
    // SAFETY: as above.
    let out_e = unsafe { core::slice::from_raw_parts_mut(exponents, out_len) };
    for ((&(p, e), op), oe) in pairs.iter().take(r.count).zip(out_p.iter_mut()).zip(out_e.iter_mut()) {
        *op = p;
        *oe = e;
    }
    // SAFETY: run checked rest for null; the caller promises writable output storage.
    unsafe { rest.write(r.rest) };
    // SAFETY: run checked written for null; the caller promises writable output storage.
    unsafe { put(written, Ok(r.count)) }
});
export!("Radical of n >= 1 (product of the distinct primes), checked in u64.", rm_sequences_radical, (n: u64, out: u64_out), {
    // SAFETY: run checked out for null; the caller promises writable output storage.
    unsafe { put(out, ricemath_sequences::factor::radical(n)) }
});
export!("Quality of the abc triple: ln(c) / ln(radical(a b c)).", rm_sequences_abc_quality, (a: u64, b: u64, c: u64, out: f64_out), {
    // SAFETY: run checked out for null; the caller promises writable output storage.
    unsafe { put(out, ricemath_sequences::factor::abc_quality(a, b, c)) }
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
        let names = "ok invalid_input overflow no_value null_pointer panic unknown_error unknown";
        for (kind, name) in names.split_whitespace().enumerate() {
            let code = i32::try_from(kind).unwrap() + 512;
            assert_eq!(rm_sequences_error_kind(code), i32::try_from(kind).unwrap());
            assert_eq!(
                // SAFETY: The function returns a static terminated string.
                unsafe { CStr::from_ptr(rm_sequences_error_kind_name(code)) }
                    .to_str()
                    .unwrap(),
                name
            );
        }
        // SAFETY: The version function returns a static terminated string.
        let version = unsafe { CStr::from_ptr(rm_sequences_version()) };
        assert_eq!(version.to_str().unwrap(), ricemath_sequences::VERSION);
        let invalid = ricemath_sequences::totient(0).unwrap_err();
        assert_eq!(error_code(&invalid, &[&[], &["alias", "n"]]), 513);
        assert_eq!(error_code(&Error::Overflow { reason: "large" }, &[]), 2);
        assert_eq!(error_code(&Error::NoValue { reason: "absent" }, &[]), 3);
        let long = "é".repeat(80);
        assert_eq!(text(&super::text::<32>(&long)).len(), 30);
        assert_eq!(text(&super::text::<128>(&long)).len(), 126);
    }
    #[cfg(feature = "std")]
    #[test]
    fn panic_becomes_stateless_fault() {
        let result: Result<(), Fault> = run(&[], &[], || panic!("test panic"));
        let detail = result.unwrap_err().detail();
        assert_eq!(detail.code, 5);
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
            // SAFETY: Both pointers refer to writable values of the required types.
            let code = unsafe { rm_sequences_totient(n, &raw mut out, &raw mut detail) };
            assert_eq!(code, 0);
            let expected = ricemath_sequences::totient(n).unwrap().to_ne_bytes();
            assert_eq!(out.to_ne_bytes(), expected);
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
        // SAFETY: The output is writable and a null detail is permitted.
        let without_detail = unsafe { rm_sequences_totient(0, &raw mut out, ptr::null_mut()) };
        assert_eq!(without_detail, code);
        assert_eq!(out, 123);
        // SAFETY: Null output is checked before dereference; detail is writable.
        let null_code = unsafe { rm_sequences_totient(0, ptr::null_mut(), &raw mut detail) };
        assert_eq!(null_code, RM_SEQUENCES_NULL_POINTER + 512);
        assert_eq!(text(&detail.field), "out");
        assert_eq!(text(&detail.reason), "the pointer is null");
        // SAFETY: Null output and null detail are checked before dereference.
        let without_detail = unsafe { rm_sequences_totient(1, ptr::null_mut(), ptr::null_mut()) };
        assert_eq!(without_detail, null_code);
    }
    #[test]
    fn detail_has_c_layout() {
        assert_eq!(size_of::<RmSequencesErrorDetail>(), 208);
        macro_rules! offsets {
            ($($field:ident: $offset:literal),*) => { $(assert_eq!(offset_of!(RmSequencesErrorDetail, $field), $offset);)* };
        }
        offsets!(code: 0, set: 4, expected: 8, found: 16, index: 24,
            expected_value: 32, found_value: 40, field: 48, reason: 80);
    }
    // Given generated fixture inputs, when each scalar export runs, then its bits and errors match the core.
    macro_rules! scalar_cases {
        ($test:ident, $ffi:ident, $ty:ty, ($($arg:ident: $argty:ty),+)) => {
            #[test]
            fn $test() {
                let mut seen = 0;
                for line in include_str!("../../tests/fixtures/values.tsv").lines() {
                    let mut cells = line.split('\t');
                    if cells.next() != Some(stringify!($test)) { continue; }
                    let mut args = cells.next().unwrap().split(';');
                    $(let $arg: $argty = args.next().unwrap().parse().unwrap();)+
                    let expected: Result<$ty, Error> = ricemath_sequences::$test($($arg),+);
                    let mut out: $ty = 123;
                    let mut detail = fault_of(&Error::Overflow { reason: "old" }, &[]).detail();
                    // SAFETY: Output and detail are separate writable objects.
                    let code = unsafe { $ffi($($arg,)+ &raw mut out, &raw mut detail) };
                    match expected {
                        Ok(value) => {
                            seen += 1;
                            assert_eq!(code, 0);
                            assert_eq!(out.to_ne_bytes(), value.to_ne_bytes());
                            assert_eq!(detail.code, 0);
                            assert_eq!(detail.field, [0; 32]);
                            assert_eq!(detail.reason, [0; 128]);
                        }
                        Err(error) => {
                            let fault = fault_of(&error, &[$(&[stringify!($arg)]),+]);
                            assert_eq!(code, fault.code);
                            assert_eq!(detail.code, code);
                            assert_eq!(text(&detail.field), fault.field);
                            assert_eq!(text(&detail.reason), fault.reason);
                            assert_eq!(out, 123);
                        }
                    }
                    // SAFETY: Output is writable; null detail is permitted.
                    let without_detail = unsafe { $ffi($($arg,)+ &raw mut out, ptr::null_mut()) };
                    assert_eq!(without_detail, code);
                    let position = [$(stringify!($arg)),+].len();
                    // SAFETY: Null output is rejected before use; detail is writable.
                    let null_code = unsafe { $ffi($($arg,)+ ptr::null_mut(), &raw mut detail) };
                    assert_eq!(null_code, positioned(RM_SEQUENCES_NULL_POINTER, Some(position)));
                    assert_eq!(detail.code, null_code);
                    assert_eq!(text(&detail.field), "out");
                    assert_eq!(text(&detail.reason), "the pointer is null");
                    // SAFETY: Null output is rejected and null detail is permitted.
                    assert_eq!(unsafe { $ffi($($arg,)+ ptr::null_mut(), ptr::null_mut()) }, null_code);
                }
                assert!(seen > 0);
            }
        };
    }
    scalar_cases!(mobius, rm_sequences_mobius, i8, (n: u64));
    scalar_cases!(divisor_count, rm_sequences_divisor_count, u64, (n: u64));
    scalar_cases!(divisor_sigma, rm_sequences_divisor_sigma, u64, (k: u32, n: u64));
    scalar_cases!(omega, rm_sequences_omega, u32, (n: u64));
    scalar_cases!(big_omega, rm_sequences_big_omega, u32, (n: u64));
    scalar_cases!(binomial, rm_sequences_binomial, u64, (n: u64, k: u64));
    scalar_cases!(catalan, rm_sequences_catalan, u64, (n: u32));
    scalar_cases!(bell, rm_sequences_bell, u64, (n: u32));
    scalar_cases!(stirling2, rm_sequences_stirling2, u64, (n: u32, k: u32));
    scalar_cases!(stirling1, rm_sequences_stirling1, u64, (n: u32, k: u32));

    scalar_cases!(factorial, rm_sequences_factorial, u64, (n: u32));
    scalar_cases!(double_factorial, rm_sequences_double_factorial, u64, (n: u32));
    scalar_cases!(subfactorial, rm_sequences_subfactorial, u64, (n: u32));
    scalar_cases!(polygonal, rm_sequences_polygonal, u64, (s: u32, n: u64));
    scalar_cases!(pyramidal, rm_sequences_pyramidal, u64, (s: u32, n: u64));
    scalar_cases!(fibonacci, rm_sequences_fibonacci, u64, (n: u32));
    scalar_cases!(lucas, rm_sequences_lucas, u64, (n: u32));

    fn list<T: core::str::FromStr>(cell: &str) -> Vec<T>
    where
        T::Err: core::fmt::Debug,
    {
        cell.trim_matches(['[', ']'])
            .split(',')
            .filter(|s| !s.is_empty())
            .map(|s| s.parse().unwrap())
            .collect()
    }

    fn rows(name: &str) -> Vec<Vec<&'static str>> {
        include_str!("../../tests/fixtures/values.tsv")
            .lines()
            .map(|l| l.split('\t').collect::<Vec<_>>())
            .filter(|c| c.first() == Some(&name))
            .map(|c| c.get(1).unwrap().split(';').collect())
            .collect()
    }

    fn old_detail() -> RmSequencesErrorDetail {
        fault_of(&Error::Overflow { reason: "old" }, &[]).detail()
    }

    // Given fixture inputs, when an option export runs, then value and flag match the core.
    #[test]
    fn polygonal_index_and_fibonacci_index_match_core() {
        let mut seen = 0;
        for args in rows("polygonal_index") {
            let s: u32 = args[0].parse().unwrap();
            let x: u64 = args[1].parse().unwrap();
            let (mut out, mut found, mut detail) = (123_u64, 77_i32, old_detail());
            // SAFETY: Outputs and detail are separate writable objects.
            let code = unsafe {
                rm_sequences_polygonal_index(s, x, &raw mut out, &raw mut found, &raw mut detail)
            };
            match ricemath_sequences::polygonal_index(s, x) {
                Ok(v) => {
                    seen += 1;
                    assert_eq!(code, 0);
                    assert_eq!(out, v.unwrap_or(0));
                    assert_eq!(found, i32::from(v.is_some()));
                    assert_eq!(detail.field, [0; 32]);
                }
                Err(e) => {
                    let fault = fault_of(&e, &[&["s"], &["x"]]);
                    assert_eq!(code, fault.code);
                    assert_eq!(text(&detail.field), fault.field);
                    assert_eq!(text(&detail.reason), fault.reason);
                    assert_eq!((out, found), (123, 77));
                }
            }
        }
        assert!(seen > 0);
        for args in rows("fibonacci_index") {
            let x: u128 = args[0].parse().unwrap();
            let (mut out, mut found, mut detail) = (123_u32, 77_i32, old_detail());
            // SAFETY: Outputs and detail are separate writable objects.
            let code = unsafe {
                rm_sequences_fibonacci_index(x, &raw mut out, &raw mut found, &raw mut detail)
            };
            let v = ricemath_sequences::fibonacci_index(x);
            assert_eq!(code, 0);
            assert_eq!(out, v.unwrap_or(0));
            assert_eq!(found, i32::from(v.is_some()));
        }
    }

    // Given null pointers, when option exports run, then the first null position wins and nothing is written.
    #[test]
    fn option_exports_null_pointers() {
        let (mut out, mut found, mut detail) = (123_u64, 77_i32, old_detail());
        // SAFETY: Null out is rejected before use; the others are writable.
        let code = unsafe {
            rm_sequences_polygonal_index(3, 6, ptr::null_mut(), &raw mut found, &raw mut detail)
        };
        assert_eq!(code, positioned(RM_SEQUENCES_NULL_POINTER, Some(2)));
        assert_eq!(text(&detail.field), "out");
        // SAFETY: Null found is rejected before use; null detail is permitted.
        let code = unsafe {
            rm_sequences_polygonal_index(3, 6, &raw mut out, ptr::null_mut(), ptr::null_mut())
        };
        assert_eq!(code, positioned(RM_SEQUENCES_NULL_POINTER, Some(3)));
        assert_eq!((out, found), (123, 77));
        let mut small = 5_u32;
        // SAFETY: Null found is rejected before use; detail is writable.
        let code = unsafe {
            rm_sequences_fibonacci_index(8, &raw mut small, ptr::null_mut(), &raw mut detail)
        };
        assert_eq!(code, positioned(RM_SEQUENCES_NULL_POINTER, Some(2)));
        assert_eq!(text(&detail.field), "found");
        assert_eq!(small, 5);
    }

    // Given fixture rows, when the transforms run, then outputs match the core and errors keep out unchanged.
    #[test]
    fn euler_transforms_match_core() {
        for (name, inverse) in [
            ("euler_transform", false),
            ("inverse_euler_transform", true),
        ] {
            let mut seen = 0;
            for args in rows(name) {
                let a: Vec<i128> = list(args[0]);
                let out_len: usize = args[1].parse().unwrap();
                let work_len: usize = args[2].parse().unwrap();
                let (mut out, mut work) =
                    (std::vec![123_i128; out_len], std::vec![123_i128; work_len]);
                let (mut want, mut want_work) = (out.clone(), work.clone());
                let f = if inverse {
                    ricemath_sequences::inverse_euler_transform
                } else {
                    ricemath_sequences::euler_transform
                };
                let expected = f(&a, &mut want, &mut want_work);
                let mut detail = old_detail();
                let args = (a.as_ptr(), a.len(), out.as_mut_ptr(), out.len());
                // SAFETY: Slices are live, separate and valid for their lengths.
                let code = unsafe {
                    let g = if inverse {
                        rm_sequences_inverse_euler_transform
                    } else {
                        rm_sequences_euler_transform
                    };
                    g(
                        args.0,
                        args.1,
                        args.2,
                        args.3,
                        work.as_mut_ptr(),
                        work.len(),
                        &raw mut detail,
                    )
                };
                if let Err(e) = expected {
                    let fault = fault_of(&e, &[&["a", "b"], &[], &["out"], &[], &["work"]]);
                    assert_eq!(code, fault.code);
                    assert_eq!(text(&detail.field), fault.field);
                    assert_eq!(text(&detail.reason), fault.reason);
                } else {
                    seen += 1;
                    assert_eq!(code, 0);
                }
                assert_eq!(out, want);
                assert_eq!(work, want_work);
            }
            assert!(seen > 0);
        }
    }

    // Given a short output, when the transform runs, then the length error is reported at out.
    #[test]
    fn euler_transform_length_error_and_nulls() {
        let a = [1_i128, 1];
        let mut out = [123_i128];
        let mut work = [123_i128; 2];
        let mut detail = old_detail();
        // SAFETY: Slices are live, separate and valid for their lengths.
        let code = unsafe {
            rm_sequences_euler_transform(
                a.as_ptr(),
                2,
                out.as_mut_ptr(),
                1,
                work.as_mut_ptr(),
                2,
                &raw mut detail,
            )
        };
        assert_eq!(code, positioned(RM_SEQUENCES_INVALID_INPUT, Some(2)));
        assert_eq!(text(&detail.field), "out");
        assert_eq!(out, [123]);
        // SAFETY: Null out is rejected before use; null detail is permitted.
        let code = unsafe {
            rm_sequences_euler_transform(
                a.as_ptr(),
                2,
                ptr::null_mut(),
                1,
                work.as_mut_ptr(),
                2,
                ptr::null_mut(),
            )
        };
        assert_eq!(code, positioned(RM_SEQUENCES_NULL_POINTER, Some(2)));
    }

    // Given fixture rows, when the buffer exports run, then buffers and flags match the core.
    #[test]
    fn fibonacci_into_and_guess_match_core() {
        for args in rows("fibonacci_into") {
            let len: usize = args[0].parse().unwrap();
            let mut out = std::vec![123_u64; len.max(1)];
            let mut want = out.clone();
            let _ = ricemath_sequences::fibonacci_into::<u64>(want.get_mut(..len).unwrap());
            let mut detail = old_detail();
            // SAFETY: The buffer is live and valid for len entries.
            let code =
                unsafe { rm_sequences_fibonacci_into(out.as_mut_ptr(), len, &raw mut detail) };
            assert!(code == 0 || code == RM_SEQUENCES_OVERFLOW);
            assert_eq!(out, want);
        }
        let mut seen = 0;
        for args in rows("guess_linear_recurrence") {
            let seq: Vec<i128> = list(args[0]);
            let out_len: usize = args[1].parse().unwrap();
            let work_len: usize = args[2].parse().unwrap();
            let (mut out, mut work) = (std::vec![123_i128; out_len], std::vec![123_u64; work_len]);
            let (mut want, mut want_work) = (out.clone(), work.clone());
            let expected =
                ricemath_sequences::guess_linear_recurrence(&seq, &mut want, &mut want_work);
            let (mut written, mut found, mut detail) = (usize::MAX, 77_i32, old_detail());
            // SAFETY: Slices are live, separate and valid; outputs are writable.
            let code = unsafe {
                rm_sequences_guess_linear_recurrence(
                    seq.as_ptr(),
                    seq.len(),
                    out.as_mut_ptr(),
                    out.len(),
                    work.as_mut_ptr(),
                    work.len(),
                    &raw mut written,
                    &raw mut found,
                    &raw mut detail,
                )
            };
            match expected {
                Ok(v) => {
                    seen += 1;
                    assert_eq!(code, 0);
                    assert_eq!(written, v.unwrap_or(0));
                    assert_eq!(found, i32::from(v.is_some()));
                }
                Err(e) => {
                    let fault = fault_of(&e, &[&["seq"], &[], &["out"], &[], &["work"]]);
                    assert_eq!(code, fault.code);
                    assert_eq!(text(&detail.field), fault.field);
                    assert_eq!((written, found), (usize::MAX, 77));
                }
            }
            assert_eq!(out, want);
            assert_eq!(work, want_work);
        }
        assert!(seen > 0);
    }

    // Given a null work pointer, when guess runs, then work is reported at position 4.
    #[test]
    fn guess_null_work() {
        let seq = [1_i128];
        let mut out = [123_i128];
        let (mut written, mut found, mut detail) = (usize::MAX, 77_i32, old_detail());
        // SAFETY: Null work is rejected before use; the others are live.
        let code = unsafe {
            rm_sequences_guess_linear_recurrence(
                seq.as_ptr(),
                1,
                out.as_mut_ptr(),
                1,
                ptr::null_mut(),
                7,
                &raw mut written,
                &raw mut found,
                &raw mut detail,
            )
        };
        assert_eq!(code, positioned(RM_SEQUENCES_NULL_POINTER, Some(4)));
        assert_eq!(text(&detail.field), "work");
        assert_eq!((written, found, out), (usize::MAX, 77, [123]));
    }

    // Given valid and invalid fixtures, when inference runs, then buffers and details match the core.
    #[test]
    fn berlekamp_massey_matches_fixtures_and_preserves_errors() {
        let mut seen = 0;
        for line in include_str!("../../tests/fixtures/values.tsv").lines() {
            let mut cells = line.split('\t');
            if cells.next() != Some("berlekamp_massey") {
                continue;
            }
            let mut args = cells.next().unwrap().split(';');
            let seq: Vec<u64> = args
                .next()
                .unwrap()
                .trim_matches(['[', ']'])
                .split(',')
                .filter(|s| !s.is_empty())
                .map(|s| s.parse().unwrap())
                .collect();
            let p = args.next().unwrap().parse().unwrap();
            let out_len = args.next().unwrap().parse().unwrap();
            let work_len = args.next().unwrap().parse().unwrap();
            let mut out = std::vec![123; out_len];
            let mut work = std::vec![123; work_len];
            let mut expected_out = out.clone();
            let mut expected_work = work.clone();
            let expected = ricemath_sequences::berlekamp_massey(
                &seq,
                p,
                &mut expected_out,
                &mut expected_work,
            );
            let mut written = usize::MAX;
            let mut detail = fault_of(&Error::Overflow { reason: "old" }, &[]).detail();
            // SAFETY: Slices are live, separate, and valid for the supplied lengths; outputs are writable.
            let code = unsafe {
                rm_sequences_berlekamp_massey(
                    seq.as_ptr(),
                    seq.len(),
                    p,
                    out.as_mut_ptr(),
                    out.len(),
                    work.as_mut_ptr(),
                    work.len(),
                    &raw mut written,
                    &raw mut detail,
                )
            };
            match expected {
                Ok(length) => {
                    seen += 1;
                    assert_eq!(code, 0);
                    assert_eq!(written.to_ne_bytes(), length.to_ne_bytes());
                    assert_eq!(detail.code, 0);
                    assert_eq!(detail.field, [0; 32]);
                    assert_eq!(detail.reason, [0; 128]);
                }
                Err(error) => {
                    let fault =
                        fault_of(&error, &[&["seq"], &[], &["p"], &["out"], &[], &["work"]]);
                    assert_eq!(code, fault.code);
                    assert_eq!(detail.code, code);
                    assert_eq!(text(&detail.field), fault.field);
                    assert_eq!(text(&detail.reason), fault.reason);
                    assert_eq!(written, usize::MAX);
                }
            }
            assert_eq!(out, expected_out);
            assert_eq!(work, expected_work);
            // SAFETY: All buffers are separate and valid; null detail is permitted.
            let without_detail = unsafe {
                rm_sequences_berlekamp_massey(
                    seq.as_ptr(),
                    seq.len(),
                    p,
                    out.as_mut_ptr(),
                    out.len(),
                    work.as_mut_ptr(),
                    work.len(),
                    &raw mut written,
                    ptr::null_mut(),
                )
            };
            assert_eq!(without_detail, code);
        }
        assert!(seen > 0);
    }

    // Given null pointers, when inference runs, then the first null position wins without buffer writes.
    #[test]
    fn berlekamp_massey_null_pointers_are_positioned() {
        for position in [0, 3, 5, 7] {
            let seq = [0];
            let mut out = [123];
            let mut work = [123; 4];
            let mut written = usize::MAX;
            let mut detail = fault_of(&Error::Overflow { reason: "old" }, &[]).detail();
            for with_detail in [true, false] {
                // SAFETY: Non-null pointers refer to separate live objects; null pointers are rejected.
                let code = unsafe {
                    rm_sequences_berlekamp_massey(
                        if position == 0 {
                            ptr::null()
                        } else {
                            seq.as_ptr()
                        },
                        1,
                        2,
                        if position == 3 {
                            ptr::null_mut()
                        } else {
                            out.as_mut_ptr()
                        },
                        1,
                        if position == 5 {
                            ptr::null_mut()
                        } else {
                            work.as_mut_ptr()
                        },
                        4,
                        if position == 7 {
                            ptr::null_mut()
                        } else {
                            &raw mut written
                        },
                        if with_detail {
                            &raw mut detail
                        } else {
                            ptr::null_mut()
                        },
                    )
                };
                assert_eq!(code, positioned(RM_SEQUENCES_NULL_POINTER, Some(position)));
                assert_eq!(detail.code, code);
                let field = match position {
                    0 => "seq",
                    3 => "out",
                    5 => "work",
                    _ => "written",
                };
                assert_eq!(text(&detail.field), field);
                assert_eq!(text(&detail.reason), "the pointer is null");
                assert_eq!(written, usize::MAX);
                assert_eq!(out, [123]);
                assert_eq!(work, [123; 4]);
            }
        }
    }

    scalar_cases!(next_prime, rm_sequences_next_prime, u64, (n: u64));
    scalar_cases!(prev_prime, rm_sequences_prev_prime, u64, (n: u64));
    scalar_cases!(nth_prime, rm_sequences_nth_prime, u64, (n: u32));

    // Given fixture inputs, when primality is exported, then the C boolean matches the core.
    #[test]
    fn primality_matches_core() {
        for args in rows("is_prime") {
            let n = args[0].parse().unwrap();
            let (mut out, mut detail) = (123, old_detail());
            // SAFETY: Output and detail are separate writable objects.
            let code = unsafe { rm_sequences_is_prime(n, &raw mut out, &raw mut detail) };
            assert_eq!((code, out), (0, i32::from(ricemath_sequences::is_prime(n))));
            assert_eq!(detail.code, 0);
            assert_eq!(
                // SAFETY: Output is writable; null detail is permitted.
                unsafe { rm_sequences_is_prime(n, &raw mut out, ptr::null_mut()) },
                0
            );
            for with_detail in [true, false] {
                // SAFETY: Null output is rejected before use; detail is writable or null.
                let code = unsafe {
                    rm_sequences_is_prime(
                        n,
                        ptr::null_mut(),
                        if with_detail {
                            &raw mut detail
                        } else {
                            ptr::null_mut()
                        },
                    )
                };
                assert_eq!(code, positioned(RM_SEQUENCES_NULL_POINTER, Some(1)));
                assert_eq!(detail.code, code);
                assert_eq!(text(&detail.field), "out");
                assert_eq!(text(&detail.reason), "the pointer is null");
            }
        }
    }

    // Given fixture lengths, when prefix exports run, then buffers match the core, including empty slices.
    macro_rules! prefix_cases {
        ($test:ident, $ffi:ident, $core:expr) => {
            #[test]
            fn $test() {
                for args in rows(stringify!($test)) {
                    let len: usize = args[0].parse().unwrap();
                    let (mut out, mut want) = (std::vec![123_u64; len], std::vec![123_u64; len]);
                    let expected = $core(&mut want);
                    let mut detail = old_detail();
                    // SAFETY: Output is valid for len entries and separate from detail.
                    let code = unsafe { $ffi(out.as_mut_ptr(), len, &raw mut detail) };
                    assert_eq!(out, want);
                    let fault = expected.err().map(|e| fault_of(&e, &[&["out"]]));
                    assert_eq!(code, fault.map_or(0, |f| f.code));
                    assert_eq!(detail.code, code);
                    assert_eq!(text(&detail.field), fault.map_or("", |f| f.field));
                    assert_eq!(text(&detail.reason), fault.map_or("", |f| f.reason));
                    // SAFETY: Output is valid; null detail is permitted.
                    assert_eq!(unsafe { $ffi(out.as_mut_ptr(), len, ptr::null_mut()) }, code);
                    for with_detail in [true, false] {
                        // SAFETY: Null out is rejected even for length zero; detail is writable or null.
                        let code = unsafe { $ffi(ptr::null_mut(), len, if with_detail { &raw mut detail } else { ptr::null_mut() }) };
                        assert_eq!(code, positioned(RM_SEQUENCES_NULL_POINTER, Some(0)));
                        assert_eq!(detail.code, code);
                        assert_eq!(text(&detail.field), "out");
                        assert_eq!(text(&detail.reason), "the pointer is null");
                    }
                }
            }
        };
    }
    prefix_cases!(
        partitions_into,
        rm_sequences_partitions_into,
        ricemath_sequences::partitions_into::<u64>
    );
    prefix_cases!(
        distinct_partitions_into,
        rm_sequences_distinct_partitions_into,
        ricemath_sequences::distinct_partitions_into::<u64>
    );
    prefix_cases!(
        primes_into,
        rm_sequences_primes_into,
        |out: &mut [u64]| {
            ricemath_sequences::primes_into(out);
            Ok::<(), Error>(())
        }
    );

    // Given fixture rows, when transforms run, then values and positioned errors match the core.
    macro_rules! transform_cases {
        ($test:ident, $ffi:ident) => {
            #[test]
            fn $test() {
                for args in rows(stringify!($test)) {
                    let a: Vec<i128> = list(args[0]);
                    let len: usize = args[1].parse().unwrap();
                    let (mut out, mut want) = (std::vec![123_i128; len], std::vec![123_i128; len]);
                    let expected = ricemath_sequences::$test(&a, &mut want);
                    let mut detail = old_detail();
                    // SAFETY: All slices and detail are separate and valid for their lengths.
                    let code = unsafe { $ffi(a.as_ptr(), a.len(), out.as_mut_ptr(), len, &raw mut detail) };
                    assert_eq!(out, want);
                    let fault = expected.err().map(|e| fault_of(&e, &[&["a"], &[], &["out"]]));
                    assert_eq!(code, fault.map_or(0, |f| f.code));
                    assert_eq!(detail.code, code);
                    assert_eq!(text(&detail.field), fault.map_or("", |f| f.field));
                    assert_eq!(text(&detail.reason), fault.map_or("", |f| f.reason));
                    if len < a.len() { assert!(out.iter().all(|v| *v == 123)); }
                    // SAFETY: Buffers are valid and separate; null detail is permitted.
                    assert_eq!(unsafe { $ffi(a.as_ptr(), a.len(), out.as_mut_ptr(), len, ptr::null_mut()) }, code);
                    for position in [0, 2] {
                        for with_detail in [true, false] {
                            out.fill(123);
                            // SAFETY: Null pointers are rejected before use; remaining pointers are valid and separate.
                            let code = unsafe { $ffi(if position == 0 { ptr::null() } else { a.as_ptr() }, a.len(), if position == 2 { ptr::null_mut() } else { out.as_mut_ptr() }, len, if with_detail { &raw mut detail } else { ptr::null_mut() }) };
                            assert_eq!(code, positioned(RM_SEQUENCES_NULL_POINTER, Some(position)));
                            assert_eq!(detail.code, code);
                            assert_eq!(text(&detail.field), if position == 0 { "a" } else { "out" });
                            assert_eq!(text(&detail.reason), "the pointer is null");
                            assert!(out.iter().all(|v| *v == 123));
                        }
                    }
                }
            }
        };
    }
    transform_cases!(binomial_transform, rm_sequences_binomial_transform);
    transform_cases!(
        inverse_binomial_transform,
        rm_sequences_inverse_binomial_transform
    );
    transform_cases!(mobius_transform, rm_sequences_mobius_transform);
    transform_cases!(
        inverse_mobius_transform,
        rm_sequences_inverse_mobius_transform
    );

    // Given fixture recurrences, when scalar exports run, then bits, scratch and errors match the core.
    macro_rules! recurrence_cases {
        ($test:ident, $ffi:ident, $ty:ty, ($($modulus:ident),*)) => {
            #[test]
            fn $test() {
                for args in rows(stringify!($test)) {
                    let coeffs: Vec<$ty> = list(args[0]);
                    let init: Vec<$ty> = list(args[1]);
                    let n = args[2].parse().unwrap();
                    let mut tail = args.iter().skip(3);
                    $(let $modulus = tail.next().unwrap().parse().unwrap();)*
                    let len: usize = tail.next().unwrap().parse().unwrap();
                    let (mut work, mut want_work) = (std::vec![123; len], std::vec![123; len]);
                    let expected = ricemath_sequences::$test(&coeffs, &init, n, $($modulus,)* &mut want_work);
                    let (mut out, mut detail) = (123, old_detail());
                    // SAFETY: Inputs, scratch, output and detail are valid and separate.
                    let code = unsafe { $ffi(coeffs.as_ptr(), coeffs.len(), init.as_ptr(), init.len(), n, $($modulus,)* work.as_mut_ptr(), len, &raw mut out, &raw mut detail) };
                    match expected {
                        Ok(value) => { assert_eq!(code, 0); assert_eq!(out.to_ne_bytes(), value.to_ne_bytes()); }
                        Err(e) => {
                            let fault = fault_of(&e, &[&["coeffs"], &[], &["init"], &[], &["n"], $(&[stringify!($modulus)],)* &["work"]]);
                            assert_eq!(code, fault.code);
                            assert_eq!(text(&detail.field), fault.field);
                            assert_eq!(text(&detail.reason), fault.reason);
                            assert_eq!(out, 123);
                        }
                    }
                    assert_eq!(detail.code, code);
                    assert_eq!(work, want_work);
                    // SAFETY: All pointers are valid and separate; null detail is permitted.
                    assert_eq!(unsafe { $ffi(coeffs.as_ptr(), coeffs.len(), init.as_ptr(), init.len(), n, $($modulus,)* work.as_mut_ptr(), len, &raw mut out, ptr::null_mut()) }, code);
                    let work_position = 5 $(+ { let _ = stringify!($modulus); 1 })*;
                    for (position, field) in [(0, "coeffs"), (2, "init"), (work_position, "work"), (work_position + 2, "out")] {
                        for with_detail in [true, false] {
                            out = 123;
                            work.fill(123);
                            // SAFETY: Null pointers are rejected; all remaining storage is valid and separate.
                            let code = unsafe { $ffi(if position == 0 { ptr::null() } else { coeffs.as_ptr() }, coeffs.len(), if position == 2 { ptr::null() } else { init.as_ptr() }, init.len(), n, $($modulus,)* if field == "work" { ptr::null_mut() } else { work.as_mut_ptr() }, len, if field == "out" { ptr::null_mut() } else { &raw mut out }, if with_detail { &raw mut detail } else { ptr::null_mut() }) };
                            assert_eq!(code, positioned(RM_SEQUENCES_NULL_POINTER, Some(position)));
                            assert_eq!(detail.code, code);
                            assert_eq!(text(&detail.field), field);
                            assert_eq!(text(&detail.reason), "the pointer is null");
                            assert_eq!(out, 123);
                            assert!(work.iter().all(|v| *v == 123));
                        }
                    }
                }
            }
        };
    }
    recurrence_cases!(
        linear_recurrence_nth,
        rm_sequences_linear_recurrence_nth,
        i128,
        ()
    );
    recurrence_cases!(
        linear_recurrence_nth_mod,
        rm_sequences_linear_recurrence_nth_mod,
        u64,
        (p)
    );
}
