Implement the numbered WebAssembly ABI for the 38 scoped functions, using the core and C error details.
Read the repository plan, provenance rules, and C binding before writing native tests first.
Validate native behavior, the wasm target and import list, then run the declared project gate.
Keep changes within the authorized binding, documentation, and necessary export additions.
Confirmed all 38 C exports exist; added the workspace crate and a boundary test, which fails because call and ABI exports do not exist yet.
- 2026-12-03T14:04:47Z launcher: no commit for 60 s; 152 s elapsed. Files changed so far: AGENTS.md, Cargo.lock, Cargo.toml, docs/worker-notes/demand-eded6d6d0e884c8fba0c531ee308082f.md, wasm/Cargo.toml, wasm/src/lib.rs.
Implemented dispatch for all 38 functions, exact-width slot encoding, bounded buffers, thread-local ABI state, and C-compatible errors. The initial boundary test now passes; next add direct-core comparisons and check lint/build.
- 2026-12-03T14:06:19Z launcher: no commit for 61 s; 244 s elapsed. Files changed so far: AGENTS.md, Cargo.lock, Cargo.toml, docs/worker-notes/demand-eded6d6d0e884c8fba0c531ee308082f.md, wasm/Cargo.toml, wasm/src/lib.rs.
The release wasm build succeeded. All 38 direct-core comparisons pass; checking C error details found an empty Euler case is valid, so changed the test to a nonempty input with missing scratch space.
Native tests and clippy pass, including an error from every module with full encoded C codes. Added ABI documentation; Node confirms the wasm module has zero imports. The full gate is running.
