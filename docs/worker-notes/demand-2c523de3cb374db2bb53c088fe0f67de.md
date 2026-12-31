I will inspect the reported Rust documentation test and its assertions.
I will update only in-scope user-facing text or the test/check that still encodes stale registry wording.
I will run the focused Rust test and any direct page check, since the whole gate is prohibited for this run.
The focused test expected a stale “in no package registry” sentence that conflicts with the current install wording; I replaced it with the actual Ada install command.
Next I will run the focused Rust test plus the page checker and its regression self-test.
