Review repository rules and the existing fixture replay test.
Fix the reported Pyright argument types within python/tests/test_replay.py.
Run focused Python validation and tools/gate.sh; record results here.
Reproduced all three Pyright findings; explicit failure branches narrow END and scalar result types. Pyright and Python Ruff checks now pass; running the Python suite next.
