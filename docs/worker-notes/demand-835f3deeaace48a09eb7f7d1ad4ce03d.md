Plan: move ci.yml gate job to shared image (digest), checkout fetch-depth 0, safe.directory, drop tool installs from gate-setup.sh, update gate-prerequisites.mjs cases.
Scope: .github/workflows only. Do not touch tools/gate.sh. Run node --test on prerequisites and gate.sh-free checks.
- 19:34 wrote ci.yml, gate-setup.sh, updated CI test command list; next: add image/checkout/setup-script cases
- 19:35 node --test gate-prerequisites: 91 pass 0 fail. next: commit
