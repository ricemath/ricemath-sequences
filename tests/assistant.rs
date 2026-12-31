//! Negative cases for the assistant checker, before the native library is built.
mod common;

use std::path::Path;
use std::process::Command;

#[test]
fn assistant_checker_detects_missing_entries_wrong_examples_and_search_misses() {
    common::replay("fibonacci", |c| {
        ricemath_sequences::fibonacci::<u64>(c.arg(0))
    });
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let checker = root.join("tools/check_assistant.py");
    // The crates.io package deliberately contains neither tools/ nor a Python requirement.
    assert!(checker.is_file() || !root.join(".git").exists());
    if !checker.is_file() {
        return;
    }
    let driver = r"
import runpy
from types import ModuleType
check = runpy.run_path('tools/check_assistant.py')
package = ModuleType('example')
package.__all__ = ['identity', 'absolute']
package.identity = lambda value: value
package.absolute = abs
package.imported_helper = lambda: None
functions = check['public'](package)
assert set(functions) == {'identity', 'absolute'}, functions
entry = {
    'function': 'identity', 'summary': 'Value left unchanged',
    'other_names': ['unchanged value', 'identity mapping'], 'group': 'numbers',
    'whole_task': True, 'inputs': [{'name': 'value', 'unit': '1', 'meaning': 'Input number'}],
    'outputs': [{'name': 'result', 'unit': '1', 'meaning': 'Unchanged number'}],
    'forms': [], 'example': {'arguments': {'value': 7}, 'result': 7}, 'source': 'definition'
}
data = {'library': 'example', 'groups': [{'id': 'numbers', 'title': 'Numbers'}],
        'functions': [entry]}
questions = [['What value is left unchanged?', 'identity']] * 20
functions = {'identity': package.identity}
assert not check['check'](data, questions, functions)
assert not check['self_test'](data, questions, functions)
empty = dict(data, functions=[])
assert 'identity: no entry' in check['check'](empty, questions, functions)
assert check['search']([entry], 'unknown words') == []
assert check['search']([entry], 'unchanged value')[:3] == ['identity']
print('assistant checker: negative cases and export discovery pass')
";
    let output = Command::new("python3")
        .current_dir(root)
        .args(["-I", "-c", driver])
        .output();
    assert!(output.is_ok(), "run assistant checker: {output:?}");
    if let Ok(output) = output {
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
    }
}
