Plan: replace SKIPPED line in kotlin/php/swift/vb gate.sh with tool check exit 1; add tools/gate.d/64-language-gate-tools.sh check; fix php comment; add CHANGELOG.d entry.
Run focused check step only, not whole gate.
Base scripts already had tool checks, no SKIPPED. Added step 64 and changelog. Testing step.
Focused step passed rc=0, grep and old-text checks clean. Committing.
