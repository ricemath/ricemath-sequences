# WebAssembly module and JavaScript wrapper

## Status

| Part | Status |
|---|---|
| 1: numbered module and native tests | Implemented in `wasm/`; not published |
| 2: JavaScript wrapper | Planned |
| 3: wrapper types and fixture gate | Planned |
| 4: wrapper guide and example | Planned |

## Module ABI

Build: `cargo build --offline --locked --release --target wasm32-unknown-unknown -p ricemath-sequences-wasm`.
The output is `target/wasm32-unknown-unknown/release/ricemath_sequences_wasm.wasm`. It has no imports, uses ordinary C exports, and needs no wasm-bindgen.

All names below have prefix `rm_sequences_wasm_`. Pointers and counts are `u32`; `call` returns `i32`, and `status_name` accepts `i32`.

| Export | Arguments | Result |
|---|---|---|
| `args` | slot count | writable f64 argument address; 0 if count exceeds limit |
| `call` | function number | status; replaces results and detail |
| `result_ptr`, `result_len` | none | f64 result address and slot count |
| `error_ptr` | none | C error detail address |
| `function_count` | none | 38 |
| `function_name` | function number | terminated core name; 0 if unknown |
| `status_name` | status | terminated name, including `bad_call` |
| `version` | none | terminated core version |

Call `args`, refresh memory views, write slots, call `call`, refresh views again, and copy the results or detail. Allocations can grow memory and detach old views. Argument/result addresses last until the next allocation or call on this instance; names/version have static lifetime. Instances own their state; calls are synchronous. The native safe `call(function, args, out)` supports the same packets without pointers.

`U` is a u64 bit pattern in one f64 slot, even for small values. `I`/`H` are signed i128/unsigned u128 in two U slots, low word first, with two's complement for I. Write/read wide slots through `DataView.setBigUint64`/`getBigUint64` (little endian), never through JavaScript floating arithmetic, which can canonicalize NaN payloads. `N` is an ordinary numeric u32 slot; booleans and i8 results are ordinary numbers. Generic unsigned core functions select u64, as in the C ABI. `T[]` input means an N element-count prefix followed by T elements; out/work arguments are N lengths for module-owned buffers. Output arrays contain all requested entries, except inferred recurrences return only the first L coefficients. An option is `[0]` for absent or `[1,value]` for present; L is N. All lists and packets are limited to 16777216 slots/elements; malformed counts, extra/missing slots, and unknown numbers return 100 (`bad_call`) with no results. Core rules and overflow are unchanged.

Success is 0 with zeroed detail. Core errors use the full C status, including positions in the original **C** parameter list; see [C return codes](c-api.md#return-codes-and-details). The detail record is the C `RmSequencesErrorDetail`, 208 bytes, aligned to 8: `code:i32@0`, `set:u32@4`, `expected:u64@8`, `found:u64@16`, `index:u64@24`, `expected_value:f64@32`, `found_value:f64@40`, `field:char[32]@48`, `reason:char[128]@80`. Strings are terminated UTF-8. Status 100 sets only `code`. The linked C library also exposes its existing C symbols; use the numbered exports for this slot protocol. No wrapper is included in this part.

| Number | Core function | Arguments | Results |
|---|---|---|---|
| 0 | totient | n:U | U |
| 1 | mobius | n:U | i8 |
| 2 | divisor_count | n:U | U |
| 3 | divisor_sigma | k:N, n:U | U |
| 4 | omega | n:U | N |
| 5 | big_omega | n:U | N |
| 6 | binomial | n:U, k:U | U |
| 7 | catalan | n:N | U |
| 8 | bell | n:N | U |
| 9 | stirling2 | n:N, k:N | U |
| 10 | stirling1 | n:N, k:N | U |
| 11 | berlekamp_massey | seq:U[], p:U, out:N, work:N | L, U[L] |
| 12 | factorial | n:N | U |
| 13 | double_factorial | n:N | U |
| 14 | subfactorial | n:N | U |
| 15 | polygonal | s:N, n:U | U |
| 16 | pyramidal | s:N, n:U | U |
| 17 | polygonal_index | s:N, x:U | option U |
| 18 | euler_transform | a:I[], out:N, work:N | I[out] |
| 19 | inverse_euler_transform | b:I[], out:N, work:N | I[out] |
| 20 | fibonacci | n:N | U |
| 21 | lucas | n:N | U |
| 22 | fibonacci_into | out:N | U[out] |
| 23 | fibonacci_index | x:H | option N |
| 24 | guess_linear_recurrence | seq:I[], out:N, work:N | option (L, I[L]) |
| 25 | linear_recurrence_nth | coeffs:I[], init:I[], n:U, work:N | I |
| 26 | linear_recurrence_nth_mod | coeffs:U[], init:U[], n:U, p:U, work:N | U |
| 27 | partitions_into | out:N | U[out] |
| 28 | distinct_partitions_into | out:N | U[out] |
| 29 | primes_into | out:N | U[out] |
| 30 | is_prime | n:U | boolean |
| 31 | next_prime | n:U | U |
| 32 | prev_prime | n:U | U |
| 33 | nth_prime | n:N | U |
| 34 | binomial_transform | a:I[], out:N | I[out] |
| 35 | inverse_binomial_transform | a:I[], out:N | I[out] |
| 36 | mobius_transform | a:I[], out:N | I[out] |
| 37 | inverse_mobius_transform | a:I[], out:N | I[out] |
