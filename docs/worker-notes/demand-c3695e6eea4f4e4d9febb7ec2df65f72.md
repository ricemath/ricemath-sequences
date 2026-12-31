Implement the assistant function catalogue and question search from repository documentation.
Inspect existing Python packaging, checks, and base changes before editing.
Keep the supplied checker intact except for repository-specific requirements.
Run focused tests and gate steps; the factory runs the full gate.
Found 43 Python API functions and no existing assistant files; preparing catalogue and checker with backend-aware export discovery.
The checker passes strict ruff; the C library builds offline. Initial Rust test revealed replay needs a closure; correcting it before validating missing catalogue failure.
