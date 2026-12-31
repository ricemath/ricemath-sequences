# Assistant metadata uses the same C library environment as the Python step.
step "Python: assistant catalogue, examples, search questions and negative cases"
PYTHONPATH="$PWD/python${PYTHONPATH:+:$PYTHONPATH}" python3 tools/check_assistant.py pyrmathsequences --self-test
PYTHONPATH="$PWD/python${PYTHONPATH:+:$PYTHONPATH}" python3 tools/check_assistant.py pyrmathsequences
