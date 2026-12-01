Task SEQ-FN-DOCS-2: add # Usage, # Errors, # Examples, # See also to 15 public functions (doc comments only).
Files: src/euler_transform.rs, fibonacci.rs, linear_recurrence.rs, partitions.rs, primes.rs.
Numbers come from spec/*.yaml, the code and PLAN.md. No code, test or fixture change.
- 1: read sources and specs; next: write the doc comments.
- 2: wrote all 15 doc blocks; # Errors omitted for is_prime, primes_into, fibonacci_index (they cannot fail).
- 3: tools/gate.sh ended GATE GREEN (a first call with a pipe was refused; the plain call ran).
- 4: small wording fix in is_prime; next: rerun the gate and commit. Last line.
