# Worker notes: SEQ-BENCHMARK-PAGE-SAYS-WHERE-THE-RATIO-HOLDS

- Plan: add processor family, rustc, date, command beside each benchmark table in docs/benchmarks.md.
- Add one sentence: ratio depends on processor; give measured range (150.5/145.9/6.5 vs 47/42/1.7).
- Rename and change the ignored timing test in tests/primes_segmented.rs: print times and ratio, check equal results, assert no time.
- Mirror the range in README.md and CHANGELOG.md (unreleased section only).
- Run only focused tests for changed files; not the whole gate.
