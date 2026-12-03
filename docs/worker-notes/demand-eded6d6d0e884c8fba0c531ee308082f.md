Implement the numbered WebAssembly ABI for the 38 scoped functions, using the core and C error details.
Read the repository plan, provenance rules, and C binding before writing native tests first.
Validate native behavior, the wasm target and import list, then run the declared project gate.
Keep changes within the authorized binding, documentation, and necessary export additions.
Confirmed all 38 C exports exist; added the workspace crate and a boundary test, which fails because call and ABI exports do not exist yet.
