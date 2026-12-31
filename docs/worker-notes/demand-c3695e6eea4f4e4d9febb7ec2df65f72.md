Task: fix the assistant checker pyright finding without changing its behavior.
Read PLAN.md and AGENTS.md, then inspect the checker and declared focused checks.
Verify the changed checker with lint, typing, and assistant checks; leave the full gate to the factory.
Reproduced the reported pyright error. Replaced direct _asdict access with getattr and callable narrowing; Ruff check and format pass.
Ruff passed; callable narrowing also needs an explicit dictionary return type for _asdict, now provided without suppressions.
Assistant self-test and normal check pass for 43 functions and 43 questions; Rust assistant test passes. Nested named tuple serialization passes. Wheel zip byte comparison passed; importing a wheel directly cannot load its shared library, so verify an installed wheel next.
Final: pyright reports 0 errors; Ruff check and format pass. Installed the existing wheel offline into target/assistant-typefix-installed and verified its resource equals the docs.
Final checker self-test, normal checker, Rust assistant test, and diff whitespace check pass; full gate intentionally deferred to factory as instructed. Work complete.
