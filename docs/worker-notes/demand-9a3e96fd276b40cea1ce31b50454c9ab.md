Implement the C library workspace member and stateless error boundary.
Keep the core and task plan unchanged; limit edits to the named files.
Write unit tests first for totient, error details, null pointers and layout.
Run focused tests, the no-default-features build and the project gate.
The tests fail on the base because the C package does not exist; added the manifest and scoped rule exception.
