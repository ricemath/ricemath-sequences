Task: fix the assistant checker pyright finding without changing its behavior.
Read PLAN.md and AGENTS.md, then inspect the checker and declared focused checks.
Verify the changed checker with lint, typing, and assistant checks; leave the full gate to the factory.
Reproduced the reported pyright error. Replaced direct _asdict access with getattr and callable narrowing; Ruff check and format pass.
