Review the existing header generator and the reported static-analysis findings.
Fix only the identified typing and dictionary-merge issues while preserving generated output.
Run focused generator checks and the declared project gate; record results here.
Reproduced all eight Pyright errors and FURB173. Marked the raising helper NoReturn and replaced dictionary unpacking with union.
Pyright reports zero errors; Refurb and all-rule Ruff pass. Header generation and --check pass with no header diff. Full gate is running.
