# Notes demand-8f9083d41dff4f20bea1dcf1fc31228f

- Plan: replace retired macOS runners macos-13 and macos-14 with macos-15-intel (x86_64) and macos-15 (arm64).
- Find every tracked file naming them with git grep, edit only those, keep other matrix values.
- Add a gate check that fails when a workflow under .github/workflows/ names macos-13 or macos-14.
- Run tools/gate.sh; it must end with GATE GREEN.
- Finding: wheels.yml already uses macos-15-intel and macos-15 (lines 32, 35). No tracked file other than gate-prerequisites.mjs names macos-13 or macos-14, and tools/gate.sh (lines 55-61) already fails on them. The gate-prerequisites.mjs test (line 329) already covers that check. No edit needed.
- The gate run was refused by the permission layer ("requires approval"). Not retried. GATE GREEN not verified here.
