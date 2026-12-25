Plan: restore the Python 0.1.2 and Rust 0.1.2 sections in CHANGELOG.md after the Unreleased part, add the other package dates, prune duplicate Unreleased entries, merge Unreleased headings into one.
Why: released sections are missing; reader sees released work as Unreleased.
Done: added Python 0.1.2 (with the 4 package dates) and Rust 0.1.2 sections before 0.1.1; removed the one Unreleased line that repeats the "plain words per function" entry. One Unreleased heading already. No test or tool compares CHANGELOG text (gate.sh only lists it as a package file), so no expected text changed.
Was: read AGENTS.md and CHANGELOG.md, edit CHANGELOG.md, check any test or tool that compares it, run only those focused checks.
