Continue the retained transform implementation and resolve the reported compilation failure.
Read the project plan, provenance rules, transform contract, and existing tests before editing.
Keep changes within the transform row plus this required work record.
Run focused Rust tests and tools/gate.sh; preserve checked arithmetic and fixture data.
Reproduced E0277 at all three usize-to-u128 conversions; replaced From with checked TryFrom and formatted the row files. Next run the full gate after the focused replay/property tests.
