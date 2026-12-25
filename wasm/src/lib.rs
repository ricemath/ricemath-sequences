//! Numbered WebAssembly ABI. See `docs/wasm.md` for slot encoding and lifetimes.
use core::cell::RefCell;
use core::ffi::CStr;
use ricemath_sequences as core_api;
use ricemath_sequences_capi as capi;
/// Malformed call status, outside the C library's error kinds.
pub const RM_SEQUENCES_WASM_BAD_CALL: i32 = 100;
const LIMIT: usize = 16_777_216;
/// Function number to static, terminated core name, in C export order.
#[rustfmt::skip]
pub const FUNCTION_NAMES: [&CStr; 51] = [
    c"totient", c"mobius", c"divisor_count", c"divisor_sigma", c"omega", c"big_omega", c"binomial", c"catalan",
    c"bell", c"stirling2", c"stirling1", c"berlekamp_massey", c"factorial", c"double_factorial", c"subfactorial", c"polygonal",
    c"pyramidal", c"polygonal_index", c"euler_transform", c"inverse_euler_transform", c"fibonacci", c"lucas", c"fibonacci_into", c"fibonacci_index",
    c"guess_linear_recurrence", c"linear_recurrence_nth", c"linear_recurrence_nth_mod", c"partitions_into", c"distinct_partitions_into", c"primes_into", c"is_prime", c"next_prime",
    c"prev_prime", c"nth_prime", c"binomial_transform", c"inverse_binomial_transform", c"mobius_transform", c"inverse_mobius_transform",
    c"motzkin", c"motzkin_u128", c"schroeder_large", c"schroeder_large_u128", c"schroeder_small", c"schroeder_small_u128", c"zigzag", c"zigzag_u128",
    c"zigzag_work_len", c"bernoulli", c"genocchi", c"prime_count_work_len", c"prime_count",
];
/// A malformed packet or a core error with its C argument positions.
#[derive(Debug)]
pub enum Fault {
    /// Invalid function number, slot count, or length.
    BadCall(&'static str),
    /// Stateless C description of the underlying core error.
    Core(capi::Fault),
}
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
#[rustfmt::skip]
trait Output { fn output(self, out: &mut Vec<f64>); }
#[rustfmt::skip]
impl<T: Wire> Output for T { fn output(self, out: &mut Vec<f64>) { self.write(out); } }
#[rustfmt::skip]
impl Output for bool { fn output(self, out: &mut Vec<f64>) { u32::from(self).write(out); } }
#[rustfmt::skip]
impl Output for i8 { fn output(self, out: &mut Vec<f64>) { out.push(f64::from(self)); } }
#[rustfmt::skip]
impl<T: Output> Output for Option<T> { fn output(self, out: &mut Vec<f64>) { u32::from(self.is_some()).write(out); if let Some(x) = self { x.output(out); } } }
#[rustfmt::skip]
fn emit<T: Wire>(values: impl IntoIterator<Item = T>, out: &mut Vec<f64>) { for x in values { x.write(out); } }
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
#[rustfmt::skip]
pub fn call(function: u32, args: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> { out.clear(); let result = dispatch(function, args, out); if result.is_err() { out.clear(); } result }
#[rustfmt::skip]
fn dispatch(function: u32, args: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> {
    if args.len() > LIMIT { return Err(Fault::BadCall("list too long")); }
    let mut r = Reader(args);
    let params: &[&[&str]] = match function {
        0 | 1 | 2 | 4 | 5 | 7 | 8 | 12 | 13 | 14 | 20 | 21 | 30 | 31 | 32 | 33 | 38..=43 | 46 => &[&["n"],&["out"]],
        3 => &[&["k"],&["n"],&["out"]],
        6 | 9 | 10 => &[&["n"],&["k"],&["out"]],
        11 => &[&["seq"],&["seq_len"],&["p"],&["out"],&["out_len"],&["work"],&["work_len"],&["written"]],
        15 | 16 => &[&["s"],&["n"],&["out"]],
        17 => &[&["s"],&["x"],&["out"],&["found"]],
        18 => &[&["a"],&["a_len"],&["out"],&["out_len"],&["work"],&["work_len"]],
        19 => &[&["b"],&["b_len"],&["out"],&["out_len"],&["work"],&["work_len"]],
        22 | 27 | 28 | 29 => &[&["out"],&["out_len"]],
        23 => &[&["x"],&["out"],&["found"]],
        24 => &[&["seq"],&["seq_len"],&["out"],&["out_len"],&["work"],&["work_len"],&["written"],&["found"]],
        25 => &[&["coeffs"],&["coeffs_len"],&["init"],&["init_len"],&["n"],&["work"],&["work_len"],&["out"]],
        26 => &[&["coeffs"],&["coeffs_len"],&["init"],&["init_len"],&["n"],&["p"],&["work"],&["work_len"],&["out"]],
        34..=37 => &[&["a"],&["a_len"],&["out"],&["out_len"]],
        44 | 45 | 48 => &[&["n"],&["work"],&["work_len"],&["out"]],
        47 => &[&["n"],&["work"],&["work_len"],&["numerator"],&["denominator"]],
        49 => &[&["x"],&["out"]],
        50 => &[&["x"],&["work"],&["work_len"],&["out"]],
        _ => return Err(Fault::BadCall("unknown function")),
    };
    let err = |e| Fault::Core(capi::fault_of(&e, params));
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
        38 => { let n = u32::read(&mut r)?; r.end()?; core_api::combinatorial::motzkin::<u64>(n).map_err(err)?.output(out); },
        39 => { let n = u32::read(&mut r)?; r.end()?; core_api::combinatorial::motzkin::<u128>(n).map_err(err)?.output(out); },
        40 => { let n = u32::read(&mut r)?; r.end()?; core_api::combinatorial::schroeder_large::<u64>(n).map_err(err)?.output(out); },
        41 => { let n = u32::read(&mut r)?; r.end()?; core_api::combinatorial::schroeder_large::<u128>(n).map_err(err)?.output(out); },
        42 => { let n = u32::read(&mut r)?; r.end()?; core_api::combinatorial::schroeder_small::<u64>(n).map_err(err)?.output(out); },
        43 => { let n = u32::read(&mut r)?; r.end()?; core_api::combinatorial::schroeder_small::<u128>(n).map_err(err)?.output(out); },
        44 => { let n = u32::read(&mut r)?; let mut work = r.buffer::<u128>()?; r.end()?; core_api::combinatorial::zigzag::<u64>(n, &mut work).map_err(err)?.output(out); },
        45 => { let n = u32::read(&mut r)?; let mut work = r.buffer::<u128>()?; r.end()?; core_api::combinatorial::zigzag::<u128>(n, &mut work).map_err(err)?.output(out); },
        46 => { let n = u32::read(&mut r)?; r.end()?; u64::try_from(core_api::combinatorial::zigzag_work_len(n)).unwrap_or(u64::MAX).output(out); },
        47 => { let n = u32::read(&mut r)?; let mut work = r.buffer::<u128>()?; r.end()?; let (num, den) = core_api::combinatorial::bernoulli(n, &mut work).map_err(err)?; num.output(out); den.output(out); },
        48 => { let n = u32::read(&mut r)?; let mut work = r.buffer::<u128>()?; r.end()?; core_api::combinatorial::genocchi(n, &mut work).map_err(err)?.output(out); },
        49 => { let x = u64::read(&mut r)?; r.end()?; u64::try_from(core_api::primes::prime_count_work_len(x)).unwrap_or(u64::MAX).output(out); },
        50 => { let x = u64::read(&mut r)?; let mut work = r.buffer::<u64>()?; r.end()?; core_api::primes::prime_count(x, &mut work).map_err(err)?.output(out); },
        _ => return Err(Fault::BadCall("unknown function")),
    }
    if out.len() > LIMIT { return Err(Fault::BadCall("result too long")); }
    Ok(())
}
#[rustfmt::skip]
fn detail(code: i32) -> capi::RmSequencesErrorDetail { capi::RmSequencesErrorDetail { code, set: 0, expected: 0, found: 0, index: 0, expected_value: 0.0, found_value: 0.0, field: [0; 32], reason: [0; 128], } }
#[rustfmt::skip]
struct State { args: Vec<f64>, out: Vec<f64>, detail: capi::RmSequencesErrorDetail, }
std::thread_local! { static STATE: RefCell<State> = RefCell::new(State { args: Vec::new(), out: Vec::new(), detail: detail(0) }); }
#[rustfmt::skip]
fn address<T>(p: *const T) -> u32 { u32::try_from(p.addr()).unwrap_or(0) }
/// Allocates the argument slots; zero means an invalid count or a native address above 32 bits.
#[rustfmt::skip]
#[unsafe(no_mangle)] pub extern "C" fn rm_sequences_wasm_args(count: u32) -> u32 { STATE.with_borrow_mut(|s| { s.out.clear(); s.detail = detail(0); let Ok(n) = usize::try_from(count) else { s.detail = detail(100); s.args.clear(); return 0; }; if n > LIMIT { s.detail = detail(100); s.args.clear(); return 0; } s.args.resize(n, 0.0); address(s.args.as_ptr()) }) }
/// Executes the current arguments and replaces the result and detail.
#[rustfmt::skip]
#[unsafe(no_mangle)] pub extern "C" fn rm_sequences_wasm_call(function: u32) -> i32 { STATE.with_borrow_mut(|s| { s.detail = match call(function, &s.args, &mut s.out) { Ok(()) => detail(0), Err(Fault::BadCall(_)) => detail(100), Err(Fault::Core(e)) => e.detail(), }; s.detail.code }) }
macro_rules! getter {
    ($name:ident, $doc:literal, $body:expr) => {
        #[doc = $doc]
        #[unsafe(no_mangle)]
        pub extern "C" fn $name() -> u32 {
            STATE.with_borrow($body)
        }
    };
}
#[rustfmt::skip]
getter!(rm_sequences_wasm_result_ptr, "Result slots address.", |s: &State| address(s.out.as_ptr()));
#[rustfmt::skip]
getter!(rm_sequences_wasm_result_len, "Result slot count.", |s: &State| u32::try_from(s.out.len()).unwrap_or(0));
#[rustfmt::skip]
getter!(rm_sequences_wasm_error_ptr, "C error detail address.", |s: &State| address(core::ptr::from_ref(&s.detail)));
/// Number of numbered functions.
#[rustfmt::skip]
#[unsafe(no_mangle)] pub extern "C" fn rm_sequences_wasm_function_count() -> u32 { 51 }
/// Static function name address; zero for unknown function numbers.
#[rustfmt::skip]
#[unsafe(no_mangle)] pub extern "C" fn rm_sequences_wasm_function_name(function: u32) -> u32 { usize::try_from(function) .ok() .and_then(|i| FUNCTION_NAMES.get(i)) .map_or(0, |s| address(s.as_ptr())) }
/// Static C status name address, including `bad_call` for 100.
#[rustfmt::skip]
#[unsafe(no_mangle)] pub extern "C" fn rm_sequences_wasm_status_name(status: i32) -> u32 { address(if status == 100 { c"bad_call".as_ptr() } else { capi::rm_sequences_error_kind_name(status) }) }
/// Static terminated core version address.
#[rustfmt::skip]
#[unsafe(no_mangle)] pub extern "C" fn rm_sequences_wasm_version() -> u32 { address(capi::rm_sequences_version()) }
#[cfg(test)]
#[rustfmt::skip]
mod tests {
    use super::*;
    fn slots<T: Wire + Copy>(values: &[T]) -> Vec<f64> { let mut out = Vec::new(); emit(values.iter().copied(), &mut out); out }
    fn check(id: u32, args: Vec<f64>, expected: Vec<f64>) {
        STATE.with_borrow_mut(|s| s.args = args);
        assert_eq!(rm_sequences_wasm_call(id), 0, "function {id}");
        STATE.with_borrow(|s| { assert_eq!(s.out.iter().map(|x| x.to_bits()).collect::<Vec<_>>(), expected.into_iter().map(f64::to_bits).collect::<Vec<_>>(), "function {id}"); assert_eq!(s.detail.code, 0); assert_eq!(s.detail.field, [0;32]); });
    }
    macro_rules! scalar_case {
        ($id:expr, $name:ident $(::<$t:ty>)?, $($x:expr),*) => {{
            let mut args = Vec::new(); $($x.write(&mut args);)*
            let mut want = Vec::new(); core_api::$name $(::<$t>)? ($($x),*).unwrap().output(&mut want); check($id, args, want);
        }};
    }
    #[test]
    fn every_function_matches_direct_core_bits() {
        scalar_case!(0, totient, 12_u64);
        scalar_case!(1, mobius, 12_u64);
        scalar_case!(2, divisor_count, 12_u64);
        scalar_case!(3, divisor_sigma::<u64>, 2_u32, 12_u64);
        scalar_case!(4, omega, 12_u64);
        scalar_case!(5, big_omega, 12_u64);
        scalar_case!(6, binomial::<u64>, 12_u64, 3_u64);
        scalar_case!(7, catalan::<u64>, 8_u32);
        scalar_case!(8, bell::<u64>, 8_u32);
        scalar_case!(9, stirling2::<u64>, 8_u32, 3_u32);
        scalar_case!(10, stirling1::<u64>, 8_u32, 3_u32);
        let seq = [0_u64,1,1,2,3,5]; let mut values = [0_u64;6]; let mut work = [0_u64;32]; let length = core_api::berlekamp_massey(&seq, 101, &mut values, &mut work).unwrap();
        let mut args = vec![6.0]; emit(seq, &mut args); 101_u64.write(&mut args); args.extend([6.0,32.0]); let mut want = Vec::new(); u32::try_from(length).unwrap().write(&mut want); emit(values.into_iter().take(length), &mut want); check(11,args,want);
        scalar_case!(12, factorial::<u64>, 12_u32);
        scalar_case!(13, double_factorial::<u64>, 12_u32);
        scalar_case!(14, subfactorial::<u64>, 12_u32);
        scalar_case!(15, polygonal::<u64>, 5_u32, 12_u64);
        scalar_case!(16, pyramidal::<u64>, 5_u32, 12_u64);
        let mut want = Vec::new(); core_api::polygonal_index(5,12).unwrap().output(&mut want); let mut args = vec![5.0]; 12_u64.write(&mut args); check(17, args, want);
        let a = [1_i128,2,3]; let mut values = [0_i128;3]; let mut work = [0_i128;3]; core_api::euler_transform(&a,&mut values,&mut work).unwrap(); let mut args = vec![3.0]; emit(a,&mut args); args.push(3.0); args.push(3.0); check(18,args,slots(&values));
        let a = [1_i128,2,3]; let mut values = [0_i128;3]; let mut work = [0_i128;3]; core_api::inverse_euler_transform(&a,&mut values,&mut work).unwrap(); let mut args = vec![3.0]; emit(a,&mut args); args.push(3.0); args.push(3.0); check(19,args,slots(&values));
        scalar_case!(20, fibonacci::<u64>, 93_u32);
        scalar_case!(21, lucas::<u64>, 12_u32);
        let mut want = [0_u64; 6]; core_api::fibonacci_into(&mut want).unwrap(); check(22, vec![6.0], slots(&want));
        let mut want = Vec::new(); core_api::fibonacci_index(144).output(&mut want); check(23, slots(&[144_u128]), want);
        let seq = [0_i128,1,1,2,3,5]; let mut values = [0_i128;6]; let mut work = [0_u64;32]; let length = core_api::guess_linear_recurrence(&seq, &mut values, &mut work).unwrap().unwrap();
        let mut args = vec![6.0]; emit(seq, &mut args); args.extend([6.0,32.0]); let mut want = vec![1.0]; u32::try_from(length).unwrap().write(&mut want); emit(values.into_iter().take(length), &mut want); check(24,args,want);
        let mut args = vec![2.0]; emit([1_i128,1], &mut args); args.push(2.0); emit([0_i128,1], &mut args); 12_u64.write(&mut args); args.push(8.0); let mut work = [0_i128;8]; let want = core_api::linear_recurrence_nth(&[1,1], &[0,1],12,&mut work).unwrap(); check(25,args,slots(&[want]));
        let mut args = vec![2.0]; emit([1_u64,1], &mut args); args.push(2.0); emit([0_u64,1], &mut args); 12_u64.write(&mut args); 101_u64.write(&mut args); args.push(8.0); let mut work = [0_u64;8]; let want = core_api::linear_recurrence_nth_mod(&[1,1], &[0,1],12,101,&mut work).unwrap(); check(26,args,slots(&[want]));
        let mut want = [0_u64; 6]; core_api::partitions_into(&mut want).unwrap(); check(27, vec![6.0], slots(&want));
        let mut want = [0_u64; 6]; core_api::distinct_partitions_into(&mut want).unwrap(); check(28, vec![6.0], slots(&want));
        let mut want = [0_u64; 6]; core_api::primes_into(&mut want); check(29, vec![6.0], slots(&want));
        check(30, slots(&[97_u64]), vec![f64::from(u32::from(core_api::is_prime(97)))]);
        scalar_case!(31, next_prime, 97_u64);
        scalar_case!(32, prev_prime, 97_u64);
        scalar_case!(33, nth_prime, 12_u32);
        let a = [1_i128,2,3]; let mut values = [0_i128;3]; core_api::binomial_transform(&a,&mut values).unwrap(); let mut args = vec![3.0]; emit(a,&mut args); args.push(3.0); check(34,args,slots(&values));
        let a = [1_i128,2,3]; let mut values = [0_i128;3]; core_api::inverse_binomial_transform(&a,&mut values).unwrap(); let mut args = vec![3.0]; emit(a,&mut args); args.push(3.0); check(35,args,slots(&values));
        let a = [1_i128,2,3]; let mut values = [0_i128;3]; core_api::mobius_transform(&a,&mut values).unwrap(); let mut args = vec![3.0]; emit(a,&mut args); args.push(3.0); check(36,args,slots(&values));
        let a = [1_i128,2,3]; let mut values = [0_i128;3]; core_api::inverse_mobius_transform(&a,&mut values).unwrap(); let mut args = vec![3.0]; emit(a,&mut args); args.push(3.0); check(37,args,slots(&values));
    }
    #[test]
    fn named_numbers_match_direct_core_bits() {
        use core_api::combinatorial as c;
        let one = |id: u32, n: u32, want: Vec<f64>| { let mut args = Vec::new(); n.write(&mut args); check(id, args, want); };
        #[expect(clippy::items_after_statements, reason = "the helper sits beside the checks that use it")]
        fn w<T: Output>(x: T) -> Vec<f64> { let mut v = Vec::new(); x.output(&mut v); v }
        one(38, 9, w(835_u64)); one(39, 9, w(835_u128)); one(40, 3, w(22_u64)); one(41, 3, w(22_u128));
        one(42, 3, w(11_u64)); one(43, 3, w(11_u128));
        let mut args = Vec::new(); 5_u32.write(&mut args); args.push(12.0); check(44, args.clone(), w(c::zigzag::<u64>(5, &mut [0; 12]).unwrap())); check(45, args, w(16_u128));
        one(46, 5, w(12_u64));
        let mut args = Vec::new(); 16_u32.write(&mut args); args.push(40.0); let mut want = Vec::new(); (-3617_i128).write(&mut want); 510_u128.write(&mut want); check(47, args, want);
        let mut args = Vec::new(); 8_u32.write(&mut args); args.push(20.0); check(48, args, w(17_i128));
        let mut args = Vec::new(); 100_u64.write(&mut args); check(49, args, w(22_u64));
        let mut args = Vec::new(); 100_u64.write(&mut args); args.push(22.0); check(50, args, w(25_u64));
        let mut args = Vec::new(); 100_u64.write(&mut args); args.push(3.0);
        STATE.with_borrow_mut(|s| s.args = args); assert_eq!(rm_sequences_wasm_call(50) & 255, 1);
    }
    #[test]
    fn names_and_malformed_calls() {
        let source = include_str!("../../capi/src/lib.rs").split("#[cfg(test)]").next().unwrap();
        let names: Vec<_> = source.lines().filter(|s| s.starts_with("export!(")).map(|s| s.split("rm_sequences_").nth(1).unwrap().split(',').next().unwrap()).take(FUNCTION_NAMES.len()).collect();
        assert_eq!(names, FUNCTION_NAMES.iter().map(|s| s.to_str().unwrap()).collect::<Vec<_>>());
        assert_eq!(rm_sequences_wasm_function_count(),51);
        for (id,args) in [(0,vec![]),(0,vec![0.0,0.0]),(51,vec![]),(7,vec![f64::NAN]),(22,vec![16_777_217.0]),(25,vec![2.0])] {
            let mut out = vec![1.0]; assert!(matches!(call(id,&args,&mut out),Err(Fault::BadCall(_)))); assert_eq!(out.len(),0);
            STATE.with_borrow_mut(|s| { s.args=args; s.out=vec![1.0]; }); assert_eq!(rm_sequences_wasm_call(id),100); assert_eq!(rm_sequences_wasm_result_len(),0);
        }
        assert_eq!(rm_sequences_wasm_args(16_777_217),0);
        let wide = [u64::MAX, 0x7ff8_1234_5678_9abc]; let mut r = Reader(&slots(&wide)); assert_eq!(u128::read(&mut r).unwrap(),u128::from(wide[0]) | (u128::from(wide[1])<<64));
        for x in [i128::MIN,i128::MAX,-1,0] { assert_eq!(i128::read(&mut Reader(&slots(&[x]))).unwrap(),x); }
    }
    #[test]
    fn every_module_error_preserves_c_detail() {
        let cases = [(0,slots(&[0_u64]),core_api::totient(0).unwrap_err()),(7,vec![100.0],core_api::catalan::<u64>(100).unwrap_err()),(12,vec![100.0],core_api::factorial::<u64>(100).unwrap_err()),(20,vec![94.0],core_api::fibonacci::<u64>(94).unwrap_err()),(32,slots(&[2_u64]),core_api::prev_prime(2).unwrap_err()),
            (27,vec![500.0],core_api::partitions_into(&mut [0_u64;500]).unwrap_err()),(34,vec![1.0,0.0,0.0,0.0],core_api::binomial_transform(&[0],&mut []).unwrap_err()),(18,vec![2.0,0.0,0.0,0.0,0.0,2.0,0.0],core_api::euler_transform(&[0,0],&mut [0,0],&mut []).unwrap_err()),
            (11,vec![0.0,f64::from_bits(4),0.0,0.0],core_api::berlekamp_massey(&[],4,&mut [],&mut []).unwrap_err()),(24,vec![1.0,0.0,0.0,0.0,0.0],core_api::guess_linear_recurrence(&[0],&mut [],&mut []).unwrap_err()),(25,vec![0.0,0.0,0.0,0.0],core_api::linear_recurrence_nth(&[],&[],0,&mut []).unwrap_err())];
        for ((id,args,e),code) in cases.into_iter().zip([257,2,2,2,3,2,769,1281,769,769,257]) {
            let Fault::Core(f) = call(id,&args,&mut Vec::new()).unwrap_err() else { panic!("expected core error {id}"); };
            let detail = f.detail(); let expected = capi::fault_of(&e,&[]).detail(); assert_eq!(detail.code,code); assert_eq!(detail.code & 255,expected.code); assert_eq!(detail.field,expected.field); assert_eq!(detail.reason,expected.reason);
            STATE.with_borrow_mut(|s| s.args=args); assert_eq!(rm_sequences_wasm_call(id),detail.code); assert_eq!(rm_sequences_wasm_result_len(),0); STATE.with_borrow(|s| assert_eq!(s.detail.field,expected.field));
        }
    }
}
