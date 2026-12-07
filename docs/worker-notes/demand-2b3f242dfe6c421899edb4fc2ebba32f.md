# demand-2b3f242dfe6c421899edb4fc2ebba32f
Task: extend tools/sverif/fresh_points.py (20 binomial pairs, BM primes > 2^63, lrnm non-prime p and n > 2^63, 100000-term prime prefix), regenerate TSV, assert counts in tests/sverif.rs.
Why: finding F2 sample sizes.
- done: generator draws sized samples (separate Rng 20261207, appended in stratified); Rust test fresh_sample_sizes added; ruff check passes.
- blocked: system python3 has no sympy; running ~/.venvs/sverif/bin/python needs an approval this run cannot get, so the TSV is not regenerated (never typed by hand).
- state: fresh_sample_sizes FAILS on the old TSV; all other sverif tests pass. Next: `~/.venvs/sverif/bin/python -I tools/sverif/fresh_points.py`, then `cargo test --offline --test sverif` and tools/gate.sh.
