Implement the C header generator and append the required gate checks.
Read the ABI declarations and lint rules; generate declarations from their fixed form.
Verify stale headers, unknown kinds, symbol mismatch, and strict C/C++ compilation.
Run the full project gate and record failures, skips, and final status here.
The initial --check failed because the generator did not exist. The ABI has native 128-bit integers; the header uses extension typedefs so strict GCC C99/C++11 accepts those ABI types. The fixed-form parser is now written.
The generator and appended gate checks are implemented. Strict Ruff, header freshness, C99, and C++11 checks pass. Symbol comparison uses process substitution rather than storing symbol lists. The full gate is running.
The changed-parameter probe exited 1 with exactly "not current: capi/include/ricemath_sequences.h"; the header was restored in finally. In-memory mutations confirmed unknown export kinds, unknown ABI types, duplicate exports, unreadable structs, and exports without declarations are rejected with the item named. Rust source was not modified. Invalid CLI arguments return usage status 2.
Workspace Rust tests and 43 C-boundary unit tests passed; the gate is now checking no_std. Observed skips so far: no C files and no JavaScript files. Symbol-removal and missing-tool probes will run after the release build.
Added duplicate-name checks for parameters, struct fields, and the combined public C namespace. Strict Ruff and --check still pass. The full gate passed no_std tests, rustdoc, and the microcontroller build and is checking Go/Perl.
The first full gate stopped at Go staticcheck because its default cache is read-only in this sandbox. No code failure was reported. Rerunning with XDG_CACHE_HOME under target/capi/cache, without changing any existing gate step.
The unknown-kind mutation also reached main and returned status 1 with unknown_probe_kind named. Running the actual appended symbol/compiler gate block with an empty PATH printed SKIPPED for nm, cc, and c++, then GATE GREEN. The rerun is still progressing through existing checks with the writable cache.
