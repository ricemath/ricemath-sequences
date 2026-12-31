I will inspect the retained Go source-reader failure and the repository rules.
I will preserve existing number forms and change only readers needed to handle generated forms.
I will reproduce the failure with focused tests, fix it, and run focused verification through mw-test.
The full gate is reserved for merge tests and will not be run in this session.
The Go argument reader does not filter directories and attempts to read src/generated/ as a file. mw-test cannot dispatch this Go file (it selects zero files and passes --collect-only to cargo); I will use a directly targeted Go test and retain its evidence.
Number-form validation passes for all 12 modules, and all fixture hashes match. The reader now skips directories and non-Rust entries, preserving its comparisons for handwritten Rust source.
The pre-fix focused Go test reproduced the exact retained error: read generated: is a directory. Rust formatting, repository lint policy, Python ruff and diff whitespace checks pass; focused Go race tests, Go lint and Rust factor checks are running. mw-test also fails to dispatch Rust tests here with an unsupported --collect-only argument, so focused cargo commands are used.
