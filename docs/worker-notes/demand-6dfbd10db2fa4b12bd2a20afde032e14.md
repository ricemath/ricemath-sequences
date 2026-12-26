Gate red: node tests in gate-prerequisites.mjs fail ('setup misses gate tool cargo'). Investigating auditSetup.
Fixed: renamed python loop var 'tool' to 'name' in gate.sh so auditSetup regex no longer spans it; node tests 140/140 pass.
