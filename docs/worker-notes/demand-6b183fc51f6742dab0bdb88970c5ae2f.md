# Worker notes demand-6b183fc51f6742dab0bdb88970c5ae2f
- Goal: make subtest 6 in wasm/tests/package.mjs accept the top-level env RUSTUP_TOOLCHAIN block in .github/workflows/npm.yml.
- Plan: read the subtest, add the two env lines to the expected text, run node --test and tools/gate.sh.
