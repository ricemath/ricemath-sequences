Task SEQ-SVERIF-FIX-R2-2: fix gate (ruff B905 baseline mismatch, fresh_sample_sizes test failure).
Plan: make zip() strict in fresh_points.py, regenerate TSV with sverif venv, adjust test counts, run gate.
- 2026-12-07T23:15:40Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/release.yml, .github/workflows/wheels.yml, .gitignore, Cargo.toml, README.md, docs/python.md, docs/release-checklist-0.1.md, docs/sverif/dod.md, docs/worker-notes/demand-41e7d22bbab24a69bba5f18fb92ccc50.md, python/LICENSE-APACHE, python/LICENSE-MIT.
- Gate: lint now green (zip strict=True already present); only failure is fresh_sample_sizes (10 fresh binomial pairs): TSV is stale vs generator.
- System python3 lacks sympy; running the sverif venv python was denied by the permission layer, so TSV could not be regenerated. Fixtures may not be typed by hand.
- Stop: needs a run that may execute the sverif venv python -I tools/sverif/fresh_points.py and commit the TSV.
