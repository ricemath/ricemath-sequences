I will inspect the reported Rust documentation test and its assertions.
I will update only in-scope user-facing text or the test/check that still encodes stale registry wording.
I will run the focused Rust test and any direct page check, since the whole gate is prohibited for this run.
The focused test expected a stale “in no package registry” sentence that conflicts with the current install wording; I replaced it with the actual Ada install command.
Next I will run the focused Rust test plus the page checker and its regression self-test.
Focused checks passed: cargo test --offline --locked -j 2 --test readme_for_users (7/7), check_pages self-test (15 cases), and check_pages (ok). The full gate was not run because this run explicitly forbids it; the review/factory owns that gate.
The task is complete with the stale test expectation corrected and no user page changes needed.
