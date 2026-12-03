Implement native fixture output and Node type/bit replay checks for the WebAssembly gate.
Read repository rules and binding contracts before editing; preserve fixture data and dependencies.
Validate fault detection, skip paths, and the full gate; record counts and timing here for launcher commit.
Read the 38-function ABI and shared fixture overflow rule; Node and the wasm target are installed.
Added Node scripts first; both failed because the gate artifact was absent. Added native records and gate integration; focused build and clippy are running.
Fixed clippy without exceptions; documented record schema and proof. Focused clippy passes; full native/wasm replay is running.
Removing Functions.fibonacci makes check-types exit 1 (0.092s); declaration restored.
Swapping binomial arguments only on wasm32 makes replay exit 1 (1.739s); source restored.
