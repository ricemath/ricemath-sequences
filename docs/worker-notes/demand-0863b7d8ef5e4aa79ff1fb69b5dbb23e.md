# Worker notes: SEQ-CHANGELOG-HAS-THE-RELEASE-0-1-2

- CHANGELOG.md already has the Python 0.1.2 and Rust 0.1.2 sections, the package dates, and one Unreleased heading; the duplicate "plain words" Unreleased entry is removed (diff against base a7cb4569).
- Post-check finding: stray root file commit-msg.txt. Moved its text to docs/worker-notes/SEQ-CHANGELOG-HAS-THE-RELEASE-0-1-2-commit-msg.txt.
- Deleting the root copy was refused by the permission system (rm). Not retried; the root file remains and must be removed by the owner or keeper.
- Gate not run in this session (time limit); CHANGELOG is not compared by any test in tools/gate.sh except an allowlist of packaged names, which is unchanged.
