Plan: change ci.yml on: line to the given text, update any test/tool reading old line, add one CHANGELOG line under Unreleased, run focused checks.
Edited ci.yml, gate-prerequisites.mjs assertion, CHANGELOG. Next: run node --test on that file.
Last: node --test gate-prerequisites.mjs 139/139 pass. Committing.
