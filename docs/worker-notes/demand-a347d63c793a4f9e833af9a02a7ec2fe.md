Implement the C header generator and append the required gate checks.
Read the ABI declarations and lint rules; generate declarations from their fixed form.
Verify stale headers, unknown kinds, symbol mismatch, and strict C/C++ compilation.
Run the full project gate and record failures, skips, and final status here.
The initial --check failed because the generator did not exist. The ABI has native 128-bit integers; the header uses extension typedefs so strict GCC C99/C++11 accepts those ABI types. The fixed-form parser is now written.
The generator and appended gate checks are implemented. Strict Ruff, header freshness, C99, and C++11 checks pass. Symbol comparison uses process substitution rather than storing symbol lists. The full gate is running.
