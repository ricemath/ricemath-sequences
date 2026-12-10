# Notes demand-58b2d02c8cfe44859baa4386dbb7e0d3
- Goal: make wasm/tests/package.mjs subtest 6 accept the top-level env RUSTUP_TOOLCHAIN block in .github/workflows/npm.yml; keep gate green.
- Plan: read subtest, edit expected text (<=15 lines, only that file), run node --test and tools/gate.sh.
