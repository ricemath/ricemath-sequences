//! Numbered WebAssembly ABI. See `docs/wasm.md` for slot encoding and lifetimes.
use core::ffi::CStr;
use std::cell::RefCell;
use ricemath_sequences as core_api;
use ricemath_sequences_capi as capi;
/// Malformed call status, outside the C library's error kinds.
pub const RM_SEQUENCES_WASM_BAD_CALL: i32 = 100;
const LIMIT: usize = 16_777_216;
/// Function number to static, terminated core name, in C export order.
#[rustfmt::skip]
pub const FUNCTION_NAMES: [&CStr; 38] = [
    c"totient",
    c"mobius",
    c"divisor_count",
    c"divisor_sigma",
    c"omega",
    c"big_omega",
    c"binomial",
    c"catalan",
    c"bell",
    c"stirling2",
    c"stirling1",
    c"berlekamp_massey",
    c"factorial",
    c"double_factorial",
    c"subfactorial",
    c"polygonal",
    c"pyramidal",
    c"polygonal_index",
    c"euler_transform",
    c"inverse_euler_transform",
    c"fibonacci",
    c"lucas",
    c"fibonacci_into",
    c"fibonacci_index",
    c"guess_linear_recurrence",
    c"linear_recurrence_nth",
    c"linear_recurrence_nth_mod",
    c"partitions_into",
    c"distinct_partitions_into",
    c"primes_into",
    c"is_prime",
    c"next_prime",
    c"prev_prime",
    c"nth_prime",
    c"binomial_transform",
    c"inverse_binomial_transform",
    c"mobius_transform",
    c"inverse_mobius_transform",
];
/// A malformed packet or a core error with its C argument positions.
#[derive(Debug)]
pub enum Fault {
    /// Invalid function number, slot count, or length.
    BadCall(&'static str),
    /// Stateless C description of the underlying core error.
    Core(capi::Fault),
}
impl From<capi::Fault> for Fault { fn from(e: capi::Fault) -> Self { Self::Core(e) } }
trait Wire: Sized {
    fn read(r: &mut Reader<'_>) -> Result<Self, Fault>;
    fn write(self, out: &mut Vec<f64>);
}
struct Reader<'a>(&'a [f64]);
#[rustfmt::skip]
impl Reader<'_> {
    fn slot(&mut self) -> Result<f64, Fault> {
        let (x, rest) = self.0.split_first().ok_or(Fault::BadCall("missing slot"))?;
        self.0 = rest; Ok(*x)
    }
    fn len(&mut self) -> Result<usize, Fault> {
        let n = usize::try_from(u32::read(self)?).map_err(|_| Fault::BadCall("length"))?;
        if n > LIMIT { return Err(Fault::BadCall("list too long")); } Ok(n)
    }
    fn list<T: Wire>(&mut self) -> Result<Vec<T>, Fault> {
        let n = self.len()?;
        if n > self.0.len() { return Err(Fault::BadCall("short list")); }
        (0..n).map(|_| T::read(self)).collect()
    }
    fn buffer<T: Default + Clone>(&mut self) -> Result<Vec<T>, Fault> { Ok(vec![T::default(); self.len()?]) }
    fn end(&self) -> Result<(), Fault> {
        if self.0.is_empty() { Ok(()) } else { Err(Fault::BadCall("extra slots")) }
    }
}
#[rustfmt::skip]
impl Wire for u64 {
    fn read(r: &mut Reader<'_>) -> Result<Self, Fault> { Ok(r.slot()?.to_bits()) }
    fn write(self, out: &mut Vec<f64>) { out.push(f64::from_bits(self)); }
}
#[rustfmt::skip]
impl Wire for u128 {
    fn read(r: &mut Reader<'_>) -> Result<Self, Fault> { Ok(Self::from(u64::read(r)?) | (Self::from(u64::read(r)?) << 64)) }
    fn write(self, out: &mut Vec<f64>) {
        let bytes = self.to_le_bytes();
        for chunk in bytes.chunks_exact(8) { if let Ok(word) = chunk.try_into() { u64::from_le_bytes(word).write(out); } }
    }
}
#[rustfmt::skip]
impl Wire for i128 {
    fn read(r: &mut Reader<'_>) -> Result<Self, Fault> { Ok(Self::from_le_bytes(u128::read(r)?.to_le_bytes())) }
    fn write(self, out: &mut Vec<f64>) { u128::from_le_bytes(self.to_le_bytes()).write(out); }
}
#[rustfmt::skip]
impl Wire for u32 {
    fn read(r: &mut Reader<'_>) -> Result<Self, Fault> { r.slot()?.to_string().parse().map_err(|_| Fault::BadCall("expected u32")) }
    fn write(self, out: &mut Vec<f64>) { out.push(f64::from(self)); }
}
trait Output { fn output(self, out: &mut Vec<f64>); }
impl<T: Wire> Output for T { fn output(self, out: &mut Vec<f64>) { self.write(out); } }
impl Output for bool { fn output(self, out: &mut Vec<f64>) { u32::from(self).write(out); } }
impl Output for i8 { fn output(self, out: &mut Vec<f64>) { out.push(f64::from(self)); } }
impl<T: Output> Output for Option<T> {
    fn output(self, out: &mut Vec<f64>) {
        u32::from(self.is_some()).write(out);
        if let Some(x) = self { x.output(out); }
    }
}
fn emit<T: Wire>(values: impl IntoIterator<Item = T>, out: &mut Vec<f64>) {
    for x in values { x.write(out); }
}
macro_rules! scalar {
    ($r:ident, $out:ident, $err:ident, $f:ident $(::<$t:ty>)?, $($arg:ident: $ty:ty),*) => {{
        $(let $arg = <$ty>::read(&mut $r)?;)*
        $r.end()?;
        core_api::$f $(::<$t>)? ($($arg),*).map_err($err)?.output($out);
    }};
}
/// Executes a numbered call, clearing `out` on every error.
/// Wide integers use bit slots, buffers use lengths; see the module ABI table.
/// # Errors
/// Returns `BadCall` for malformed packets and `Core` for core errors.
pub fn call(function: u32, args: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> {
    out.clear();
    let result = dispatch(function, args, out);
    if result.is_err() { out.clear(); }
    result
}
#[rustfmt::skip]
fn dispatch(function: u32, args: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> {
    if args.len() > LIMIT { return Err(Fault::BadCall("list too long")); }
    let mut r = Reader(args);
    let params: &[&[&str]] = match function {
        0 => &[&["n"],&["out"]],
        1 => &[&["n"],&["out"]],
        2 => &[&["n"],&["out"]],
        3 => &[&["k"],&["n"],&["out"]],
        4 => &[&["n"],&["out"]],
        5 => &[&["n"],&["out"]],
        6 => &[&["n"],&["k"],&["out"]],
        7 => &[&["n"],&["out"]],
        8 => &[&["n"],&["out"]],
        9 => &[&["n"],&["k"],&["out"]],
        10 => &[&["n"],&["k"],&["out"]],
        11 => &[&["seq"],&["seq_len"],&["p"],&["out"],&["out_len"],&["work"],&["work_len"],&["written"]],
        12 => &[&["n"],&["out"]],
        13 => &[&["n"],&["out"]],
        14 => &[&["n"],&["out"]],
        15 => &[&["s"],&["n"],&["out"]],
        16 => &[&["s"],&["n"],&["out"]],
        17 => &[&["s"],&["x"],&["out"],&["found"]],
        18 => &[&["a"],&["a_len"],&["out"],&["out_len"],&["work"],&["work_len"]],
        19 => &[&["b"],&["b_len"],&["out"],&["out_len"],&["work"],&["work_len"]],
        20 => &[&["n"],&["out"]],
        21 => &[&["n"],&["out"]],
        22 => &[&["out"],&["out_len"]],
        23 => &[&["x"],&["out"],&["found"]],
        24 => &[&["seq"],&["seq_len"],&["out"],&["out_len"],&["work"],&["work_len"],&["written"],&["found"]],
        25 => &[&["coeffs"],&["coeffs_len"],&["init"],&["init_len"],&["n"],&["work"],&["work_len"],&["out"]],
        26 => &[&["coeffs"],&["coeffs_len"],&["init"],&["init_len"],&["n"],&["p"],&["work"],&["work_len"],&["out"]],
        27 => &[&["out"],&["out_len"]],
        28 => &[&["out"],&["out_len"]],
        29 => &[&["out"],&["out_len"]],
        30 => &[&["n"],&["out"]],
        31 => &[&["n"],&["out"]],
        32 => &[&["n"],&["out"]],
        33 => &[&["n"],&["out"]],
        34 => &[&["a"],&["a_len"],&["out"],&["out_len"]],
        35 => &[&["a"],&["a_len"],&["out"],&["out_len"]],
        36 => &[&["a"],&["a_len"],&["out"],&["out_len"]],
        37 => &[&["a"],&["a_len"],&["out"],&["out_len"]],
        _ => return Err(Fault::BadCall("unknown function")),
    };
    let err = |e| capi::fault_of(&e, params);
    match function {
        0 => scalar!(r, out, err, totient, a: u64),
        1 => scalar!(r, out, err, mobius, a: u64),
        2 => scalar!(r, out, err, divisor_count, a: u64),
        3 => scalar!(r, out, err, divisor_sigma::<u64>, a: u32, b: u64),
        4 => scalar!(r, out, err, omega, a: u64),
        5 => scalar!(r, out, err, big_omega, a: u64),
        6 => scalar!(r, out, err, binomial::<u64>, a: u64, b: u64),
        7 => scalar!(r, out, err, catalan::<u64>, a: u32),
        8 => scalar!(r, out, err, bell::<u64>, a: u32),
        9 => scalar!(r, out, err, stirling2::<u64>, a: u32, b: u32),
        10 => scalar!(r, out, err, stirling1::<u64>, a: u32, b: u32),
        11 => { let seq = r.list::<u64>()?; let p = u64::read(&mut r)?; let mut values = r.buffer::<u64>()?; let mut work = r.buffer::<u64>()?; r.end()?; let length = core_api::berlekamp_massey(&seq, p, &mut values, &mut work).map_err(err)?; u32::try_from(length).map_err(|_| Fault::BadCall("length"))?.write(out); emit(values.into_iter().take(length), out); },
        12 => scalar!(r, out, err, factorial::<u64>, a: u32),
        13 => scalar!(r, out, err, double_factorial::<u64>, a: u32),
        14 => scalar!(r, out, err, subfactorial::<u64>, a: u32),
        15 => scalar!(r, out, err, polygonal::<u64>, a: u32, b: u64),
        16 => scalar!(r, out, err, pyramidal::<u64>, a: u32, b: u64),
        17 => scalar!(r, out, err, polygonal_index, a: u32, b: u64),
        18 => { let a = r.list::<i128>()?; let mut values = r.buffer::<i128>()?; let mut work = r.buffer::<i128>()?; r.end()?; core_api::euler_transform(&a, &mut values, &mut work).map_err(err)?; emit(values, out); },
        19 => { let a = r.list::<i128>()?; let mut values = r.buffer::<i128>()?; let mut work = r.buffer::<i128>()?; r.end()?; core_api::inverse_euler_transform(&a, &mut values, &mut work).map_err(err)?; emit(values, out); },
        20 => scalar!(r, out, err, fibonacci::<u64>, a: u32),
        21 => scalar!(r, out, err, lucas::<u64>, a: u32),
        22 => { let mut values = r.buffer::<u64>()?; r.end()?; core_api::fibonacci_into(&mut values).map_err(err)?; emit(values, out); },
        23 => { let a = u128::read(&mut r)?; r.end()?; core_api::fibonacci_index(a).output(out); },
        24 => { let seq = r.list::<i128>()?; let mut values = r.buffer::<i128>()?; let mut work = r.buffer::<u64>()?; r.end()?; let length = core_api::guess_linear_recurrence(&seq, &mut values, &mut work).map_err(err)?; u32::from(length.is_some()).write(out); if let Some(length) = length { u32::try_from(length).map_err(|_| Fault::BadCall("length"))?.write(out); emit(values.into_iter().take(length), out); } },
        25 => { let coeffs = r.list::<i128>()?; let init = r.list::<i128>()?; let n = u64::read(&mut r)?; let mut work = r.buffer::<i128>()?; r.end()?; core_api::linear_recurrence_nth(&coeffs, &init, n, &mut work).map_err(err)?.write(out); },
        26 => { let coeffs = r.list::<u64>()?; let init = r.list::<u64>()?; let n = u64::read(&mut r)?; let p = u64::read(&mut r)?; let mut work = r.buffer::<u64>()?; r.end()?; core_api::linear_recurrence_nth_mod(&coeffs, &init, n, p, &mut work).map_err(err)?.write(out); },
        27 => { let mut values = r.buffer::<u64>()?; r.end()?; core_api::partitions_into(&mut values).map_err(err)?; emit(values, out); },
        28 => { let mut values = r.buffer::<u64>()?; r.end()?; core_api::distinct_partitions_into(&mut values).map_err(err)?; emit(values, out); },
        29 => { let mut values = r.buffer::<u64>()?; r.end()?; core_api::primes_into(&mut values); emit(values, out); },
        30 => { let a = u64::read(&mut r)?; r.end()?; core_api::is_prime(a).output(out); },
        31 => scalar!(r, out, err, next_prime, a: u64),
        32 => scalar!(r, out, err, prev_prime, a: u64),
        33 => scalar!(r, out, err, nth_prime, a: u32),
        34 => { let a = r.list::<i128>()?; let mut values = r.buffer::<i128>()?; r.end()?; core_api::binomial_transform(&a, &mut values).map_err(err)?; emit(values, out); },
        35 => { let a = r.list::<i128>()?; let mut values = r.buffer::<i128>()?; r.end()?; core_api::inverse_binomial_transform(&a, &mut values).map_err(err)?; emit(values, out); },
        36 => { let a = r.list::<i128>()?; let mut values = r.buffer::<i128>()?; r.end()?; core_api::mobius_transform(&a, &mut values).map_err(err)?; emit(values, out); },
        37 => { let a = r.list::<i128>()?; let mut values = r.buffer::<i128>()?; r.end()?; core_api::inverse_mobius_transform(&a, &mut values).map_err(err)?; emit(values, out); },
        _ => return Err(Fault::BadCall("unknown function")),
    }
    if out.len() > LIMIT { return Err(Fault::BadCall("result too long")); }
    Ok(())
}
fn detail(code: i32) -> capi::RmSequencesErrorDetail {
    capi::RmSequencesErrorDetail { code, set: 0, expected: 0, found: 0, index: 0,
        expected_value: 0.0, found_value: 0.0, field: [0; 32], reason: [0; 128] }
}
struct State { args: Vec<f64>, out: Vec<f64>, detail: capi::RmSequencesErrorDetail }
std::thread_local! { static STATE: RefCell<State> = RefCell::new(State { args: Vec::new(), out: Vec::new(), detail: detail(0) }); }
fn address<T>(p: *const T) -> u32 { u32::try_from(p.addr()).unwrap_or(0) }
/// Allocates the argument slots; zero means an invalid count or a native address above 32 bits.
#[unsafe(no_mangle)]
pub extern "C" fn rm_sequences_wasm_args(count: u32) -> u32 {
    STATE.with_borrow_mut(|s| {
        s.out.clear(); s.detail = detail(0);
        let Ok(n) = usize::try_from(count) else { s.detail = detail(100); s.args.clear(); return 0; };
        if n > LIMIT { s.detail = detail(100); s.args.clear(); return 0; }
        s.args.resize(n, 0.0); address(s.args.as_ptr())
    })
}
/// Executes the current arguments and replaces the result and detail.
#[unsafe(no_mangle)]
pub extern "C" fn rm_sequences_wasm_call(function: u32) -> i32 {
    STATE.with_borrow_mut(|s| {
        s.detail = match call(function, &s.args, &mut s.out) {
            Ok(()) => detail(0), Err(Fault::BadCall(_)) => detail(100), Err(Fault::Core(e)) => e.detail(),
        }; s.detail.code
    })
}
macro_rules! getter {
    ($name:ident, $doc:literal, $body:expr) => {
        #[doc = $doc]
        #[unsafe(no_mangle)]
        pub extern "C" fn $name() -> u32 { STATE.with_borrow($body) }
    };
}
getter!(rm_sequences_wasm_result_ptr, "Result slots address.", |s: &State| address(s.out.as_ptr()));
getter!(rm_sequences_wasm_result_len, "Result slot count.", |s: &State| u32::try_from(s.out.len()).unwrap_or(0));
getter!(rm_sequences_wasm_error_ptr, "C error detail address.", |s: &State| address(core::ptr::from_ref(&s.detail)));
/// Number of numbered functions.
#[unsafe(no_mangle)]
pub extern "C" fn rm_sequences_wasm_function_count() -> u32 { 38 }
/// Static function name address; zero for unknown function numbers.
#[unsafe(no_mangle)]
pub extern "C" fn rm_sequences_wasm_function_name(function: u32) -> u32 {
    usize::try_from(function).ok().and_then(|i| FUNCTION_NAMES.get(i)).map_or(0, |s| address(s.as_ptr()))
}
/// Static C status name address, including `bad_call` for 100.
#[unsafe(no_mangle)]
pub extern "C" fn rm_sequences_wasm_status_name(status: i32) -> u32 {
    address(if status == 100 { c"bad_call".as_ptr() } else { capi::rm_sequences_error_kind_name(status) })
}
/// Static terminated core version address.
#[unsafe(no_mangle)]
pub extern "C" fn rm_sequences_wasm_version() -> u32 { address(capi::rm_sequences_version()) }
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bad_calls_clear_results() {
        let mut out = vec![1.0];
        assert!(call(0, &[], &mut out).is_err());
        assert!(out.is_empty());
        assert!(call(38, &[], &mut out).is_err());
        assert_eq!(rm_sequences_wasm_call(38), 100);
        assert_eq!(rm_sequences_wasm_result_len(), 0);
    }
}
