# Worker notes: SEQ-SVERIF-FIX-R3-2-WASM-FRESH-REPLAY
Plan: add a node script under wasm/tests/ that replays tests/sverif/generated/fresh_points.tsv
through the wasm build, compares the 38 export names and .d.ts names with the Rust names,
maps status values to names, and checks u64/u128/i128 args above 2^53. Then note it in
docs/sverif/report.md and run tools/gate.sh.
- explore: layout, gate, existing wasm tests.
- fresh-replay.mjs written; 272 fresh rows, 38 names, 8 statuses, wide args pass. Hooked into replay.mjs (gate step). Next: report.md, gate.
- added checkBoundaries (D5.20 wasm, u64 limits via BigInt recurrences); report rows D5.8-D5.11, D5.20, D5.21, F2 updated. Full gate running.
- 2026-12-08T05:52:45Z launcher: no commit for 60 s; 241 s elapsed. Files changed so far: docs/sverif/report.md, docs/worker-notes/demand-3651dbeb2dfa437faea4b7d1feecfb33.md, wasm/tests/fresh-replay.mjs, wasm/tests/replay.mjs.
- 2026-12-08T05:53:45Z launcher: no commit for 60 s; 301 s elapsed. Files changed so far: docs/sverif/report.md, docs/worker-notes/demand-3651dbeb2dfa437faea4b7d1feecfb33.md, wasm/tests/fresh-replay.mjs, wasm/tests/replay.mjs.
- 2026-12-08T05:54:46Z launcher: no commit for 60 s; 361 s elapsed. Files changed so far: docs/sverif/report.md, docs/worker-notes/demand-3651dbeb2dfa437faea4b7d1feecfb33.md, wasm/tests/fresh-replay.mjs, wasm/tests/replay.mjs.
- 2026-12-08T05:55:46Z launcher: no commit for 60 s; 422 s elapsed. Files changed so far: docs/sverif/report.md, docs/worker-notes/demand-3651dbeb2dfa437faea4b7d1feecfb33.md, wasm/tests/fresh-replay.mjs, wasm/tests/replay.mjs.
- 2026-12-08T05:56:47Z launcher: no commit for 60 s; 482 s elapsed. Files changed so far: docs/sverif/report.md, docs/worker-notes/demand-3651dbeb2dfa437faea4b7d1feecfb33.md, wasm/tests/fresh-replay.mjs, wasm/tests/replay.mjs.
- 2026-12-08T05:57:47Z launcher: no commit for 60 s; 542 s elapsed. Files changed so far: docs/sverif/report.md, docs/worker-notes/demand-3651dbeb2dfa437faea4b7d1feecfb33.md, wasm/tests/fresh-replay.mjs, wasm/tests/replay.mjs.
- 2026-12-08T05:58:47Z launcher: no commit for 60 s; 603 s elapsed. Files changed so far: docs/sverif/report.md, docs/worker-notes/demand-3651dbeb2dfa437faea4b7d1feecfb33.md, wasm/tests/fresh-replay.mjs, wasm/tests/replay.mjs.
- 2026-12-08T05:59:48Z launcher: no commit for 60 s; 663 s elapsed. Files changed so far: docs/sverif/report.md, docs/worker-notes/demand-3651dbeb2dfa437faea4b7d1feecfb33.md, wasm/tests/fresh-replay.mjs, wasm/tests/replay.mjs.
- 2026-12-08T06:00:48Z launcher: no commit for 60 s; 724 s elapsed. Files changed so far: docs/sverif/report.md, docs/worker-notes/demand-3651dbeb2dfa437faea4b7d1feecfb33.md, wasm/tests/fresh-replay.mjs, wasm/tests/replay.mjs.
- 2026-12-08T06:01:48Z launcher: no commit for 60 s; 784 s elapsed. Files changed so far: docs/sverif/report.md, docs/worker-notes/demand-3651dbeb2dfa437faea4b7d1feecfb33.md, wasm/tests/fresh-replay.mjs, wasm/tests/replay.mjs.
- full gate: exit 0, last line GATE GREEN (wasm step prints the fresh replay line). Done.
