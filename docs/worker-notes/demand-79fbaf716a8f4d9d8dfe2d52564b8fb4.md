# worker notes
- Plan: add bernoulli, genocchi, zigzag_u128 to matlab/ as wrappers over the C API, with a coverage test that reads the C header.
- Why: the user page lists them as not in MATLAB; the C header declares them.
- Gate: run only focused tests (not full gate, too slow).
- Fixed gen_mex.py lint (E501, Q003) which broke check_lints R5; string values unchanged.
- Final: gate failure was check_lints R5 on gen_mex.py; fixed and verified (ruff baseline, check_lints, gen_mex --check, check_pages). MATLAB/Octave not installed here, so matlab tests not run.
