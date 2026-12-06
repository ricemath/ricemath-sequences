Implement MATLAB two-output errors and fixture replay using the authorized binding paths.
Read the plan, provenance, wrapper generator, MEX boundary, and native replay format first.
Write error tests before implementation, then validate focused Octave tests and the full gate.
Preserve exact value bits and C detail fields; leave fixtures and gate unchanged.
Error tests written first; existing wrappers reject two outputs as expected. Exact replay also needs lossless integer transport and fixture buffer capacities, which the numeric-only wrappers cannot express.
Implementing generated lossless slot calls through every public wrapper, alongside existing numeric forms; C error records will remain per-call with no shared state.
