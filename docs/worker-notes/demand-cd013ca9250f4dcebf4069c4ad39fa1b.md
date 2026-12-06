Implement MATLAB two-output errors and fixture replay using the authorized binding paths.
Read the plan, provenance, wrapper generator, MEX boundary, and native replay format first.
Write error tests before implementation, then validate focused Octave tests and the full gate.
Preserve exact value bits and C detail fields; leave fixtures and gate unchanged.
Error tests written first; existing wrappers reject two outputs as expected. Exact replay also needs lossless integer transport and fixture buffer capacities, which the numeric-only wrappers cannot express.
Implementing generated lossless slot calls through every public wrapper, alongside existing numeric forms; C error records will remain per-call with no shared state.
Generated wrappers and MEX now support two outputs and exact slot records. Focused error and replay tests are running; replay checks every native R status, field, result word, function coverage and END count.
First replay exposed Octave sscanf hex conversion rounding via double; replaced it with exact 32-bit-half parsing. Both output-form tests pass; full gate and corrected replay are running.
The first gate stopped at lint standard v1 because generator formatting introduced long lines and quoting lint. Correcting these without changing lint configuration; C lint checks run separately.
Separated generator input declarations from result encoding to satisfy the fixed Python complexity lint. No fixture, gate, core, or C ABI changes are needed.
Corrected counted-result ABI headers for Berlekamp–Massey and recurrence guessing. Split C evaluation/error formatting helpers to meet complexity limits; rerunning the complete Octave suite with elapsed timing.
C lint and generator lint now pass. Vectorized exact hex parsing to keep the full fixture replay below one minute instead of decoding each output word in an interpreted loop.
