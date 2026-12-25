Plan: check matlab/ for bernoulli, genocchi, zigzag_u128; add missing MATLAB wrappers in the style of finished functions; add replay tests against tests/generated/named_numbers.tsv; update docs/pages/functions.md and CHANGELOG.md.
Why: MATLAB user page lists these as not in this language; the C header and Rust source define them.
Status: MATLAB wrappers, tests, docs, changelog already on branch. Checking gen_mex --check and Octave tests now.
Building capi release lib + mex for focused Octave tests (gate step 627-632 equivalent).
Fixed test_replay exclusion list (zigzag_u128, bernoulli, genocchi have reference rows in test_named_numbers). Re-running replay.
test_replay exclusion: added zigzag too (only names missing from fixture are named-number functions).
