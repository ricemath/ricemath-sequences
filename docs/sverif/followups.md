KEY_TAIL: SVERIF-FIX-REMAINING-BOUNDARY-COVERAGE
TITLE: Complete the four-surface overflow-boundary evidence
SIZE: m
DEPENDS_ON: none
TEXT: F2 remains grade B. D5.5 and D5.21 are independently confirmed, as are the wasm binomial and Stirling repair sweeps. D5.20 remains SKIPPED because the supplied C, Go and Python boundary tests do not cover every family in D3.5 and D3.10. Add verification tests without changing the implementation or the criteria. Use independent exact recurrences, not typed fixture values. No forbidden source is needed.
CRITERIA:
1. Given C and Go binomial, stirling1 and stirling2, when each width supported by the surface is swept against independent exact rows, then the last fitting row equals the oracle and an overflowing entry in the next row reports Overflow. Evidence: capi/tests/replay.rs and go/sverif_fresh_test.go, new boundary tests.
2. Given the Python ctypes surface, when binomial, stirling1, stirling2 and both partition prefixes are swept, then the last fitting row or prefix equals the independent exact oracle and one step past the limit reports Overflow. Evidence: python/tests/test_sverif_fresh.py, new boundary tests.
3. Given the completed checks, when D5.20 is reassessed, then report.md records the results for each surface and its final grade equals the lowest remaining open finding. Evidence: tests/sverif.rs::report_grade_equals_lowest_open_finding.
