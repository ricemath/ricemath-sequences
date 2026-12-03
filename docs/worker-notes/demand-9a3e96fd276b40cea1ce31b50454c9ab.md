Implement the C library workspace member and stateless error boundary.
Keep the core and task plan unchanged; limit edits to the named files.
Write unit tests first for totient, error details, null pointers and layout.
Run focused tests, the no-default-features build and the project gate.
The tests fail on the base because the C package does not exist; added the manifest and scoped rule exception.
Focused tests, clippy and the required no-default-features rlib build pass; now cover encoding, UTF-8 truncation, panic containment and fixed functions.
All six focused unit tests pass in under a second; clippy passes with no new exceptions. Running the full project gate.
The gate has passed lint, workspace tests and fixture/report verification so far; checking final platform steps and the task line limit.
The gate reached Go checks but staticcheck could not write its default cache; rerunning with temporary cache directories, without changing repository configuration.
