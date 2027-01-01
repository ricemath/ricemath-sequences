I will inspect the retained implementation against the fifteen language gaps and repository rules.
I will repair only missing behavior, replay coverage, and generated documentation within task scope.
I will run focused language and generator checks; the full gate is reserved for the factory.
Inspection confirmed existing Ada/Go replay tests and COBOL version coverage. Excel has no wasm entry points for its remaining operations; a new boundary test checks that the exceptions are documented accurately.
Added the two remaining Excel technical exceptions, corrected the guide's C/API distinction, and regenerated the gap lists. Language checks, page checks and all gate-listed generators pass; focused Node tests now verify the wasm boundary and all fifteen requested gaps.
Excel ESLint and Prettier checks pass. mw-test does not recognize Node tests and incorrectly sends --collect-only to Cargo, so I am using the repository's direct Node command and focused native language commands instead.
Focused Go named-number replay passed; MATLAB header coverage passed 2/2; COBOL static replay passed (2347 fixtures, 86 array checks, 828 named rows). The base comparison confirms exactly fifteen gap removals and zero additions. No Rust result, header or checker changed.
COBOL shared replay and C export parity also passed. All gate-listed generators, fixture hashes, page checks, Node metadata, and whitespace checks are green. Ada tests built successfully; final validation is checking the existing Ada replay. The full gate remains reserved for the factory.
