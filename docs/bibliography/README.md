# Register of sources and methods

Files: `works.toml` (one table for each work, key = first author and year, for example
`[brent1973]`), `functions.toml` (one table for each public function), `../methods/<module>.md`
(one section for each function that is not `same-as`), `../missing-citations.txt`
(`name<TAB>reason`, one line for each function that is not complete) and `first-gaps.txt` (the gap
names at the start; the list only gets shorter).

`works.toml` keys: `kind` (paper, book, standard, report, dataset, web, code), `authors` (list),
`title`, `year`, and when they exist `container`, `volume`, `issue`, `pages`, `publisher`, `edition`,
`doi`, `url`; `checked` = where the data were checked and the date, or "no". The data say what
was published, not that anyone read the work.

`functions.toml` keys for `["name"]` or `["Type::method"]` (`["Type::*"]` covers the plain
accessors of a type): `kind` (published, textbook, derived, definition, algorithm, constants,
same-as); `method` = `docs/methods/<module>.md#<heading>`; `refs` = list of
`{work, locator, read, via, role}` with `read` = direct, via (then `via` = the key of the work that
was read) or none, and `role` = formula, algorithm, constants, range or see-also; `of` (same-as only:
the plain function; no refs); `note`.

A function is complete when it is: definition or derived, with the definition or a full derivation
from stated starting equations in its section; or another kind with one ref that has a locator and
`read` direct or via; or same-as a complete function. Fitted coefficients cannot be derived. A work
that nobody read has `read = "none"` and `locator = "missing"`.

Commands: `python3 -I tools/bibliography.py --write` writes `works.bib` and
`docs/pages/bibliography.md`; `--check` (run by the gate) names each fault and what to write.
The check scans the modules listed in `MODULES` of the tool.
Owner decision of 2026-12-25: a function whose only named source is a paid standard stays in the
gap list with the reason "only a paid standard; closed by the owner's decision of 2026-12-25".
