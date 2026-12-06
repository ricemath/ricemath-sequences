Fix the two reported generator FURB113 findings using code.extend.
Read repository scope and provenance before editing.
Keep generated output unchanged and validate with the project gate.
Replaced both reported append sequences with tuple-based extend; generator --check and diff whitespace check passed. Full gate is running.
