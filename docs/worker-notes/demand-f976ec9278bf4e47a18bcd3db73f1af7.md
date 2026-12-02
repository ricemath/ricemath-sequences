Verify the existing Go arithmetic and fixture replay work against the Rust definitions.
Keep changes within the five Go task files plus these required worker notes.
Write missing tests first, check replay rejection with a temporary perturbation, then restore.
Run the focused Go race tests and the declared project gate; leave git writes to the launcher.
The inherited arithmetic tests do not compile because the replay helper is absent. CodeGraph reports an empty index; direct Rust source reads establish exact equality with no tolerance.
Added the missing exact replay helper and all six internal arithmetic test ports. The initial focused run failed to compile as expected; the restored implementation is now under race testing.
Formatted the inherited Go ports and added replay guard tests for 1e-6 and 2^-40 perturbations, missing function rows, and wrong input names. Focused race tests and lint are running.
The focused race run passed all 790 rows (sigma also replays as U128). Fixed lint findings by bounding the factor exponent conversion, tracking the previous prime, removing an unused helper, and splitting worst-error calculation.
Both 1e-6 and 2^-40 sigma perturbations were rejected with a single failed-rows report; normal results pass. Lint is clean. Extended the generic formatter and type limits to Rust Out shapes (optional values, lists, and pairs).
The gate passed all Rust checks, then staticcheck failed because its default cache is read-only. Retrying unchanged checks with XDG_CACHE_HOME in /tmp; added coverage for optional, list, pair, and nested output limits.
The gate reached Go lint and found exhaustive-switch and builtin-shadowing issues in the new generic output formatter. Replaced the enum switch with conditions and renamed delimiters; rerunning the gate.
The final gate is still running. Scope contains only the five Go task files plus required worker notes; the formatted Go implementation and tests total 888 lines, exceeding the packet limit of 400 lines.
Final validation: tools/gate.sh exited 0 with last line GATE GREEN, including Go race tests, all lint checks, and cross builds. All 790 fixture rows pass; 1e-6 and 2^-40 perturbations fail as required. The 400-line limit remains unmet (888 formatted Go lines); no git writes were performed.
