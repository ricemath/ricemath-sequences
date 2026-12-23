Plan: add private Montgomery form for odd moduli in src/arith.rs (pow_mod, is_prime), keep even path unchanged.
Add Rust tests comparing against copy of old code, bench by hand, record in docs/benchmarks.md, update functions.md + CHANGELOG.
Run focused tests, then tools/gate.sh.
- turn: wrote Mont struct + pow_mod_odd + tests + ignored bench in src/arith.rs; running cargo test arith
- release bench run done; next: docs/benchmarks.md, functions.md, CHANGELOG, gate
