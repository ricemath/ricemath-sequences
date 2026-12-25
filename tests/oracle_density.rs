//! Density option and integer grid regression checks.
mod common;
mod tool_present;

use ricemath_sequences::fibonacci::fibonacci;
use std::process::Command;
use tool_present::tool_present;

const SCRIPT: &str = r"
import ast
import argparse
import heapq
import itertools
import hashlib
import sys
from types import SimpleNamespace
import pathlib
import tempfile
from collections import Counter
from pathlib import Path
source = Path('tools/oracle/gen_fixtures.py').read_text()
tree = ast.parse(source)
names = {'dense_grid', 'dense_candidates', 'densify', 'lcg', 'output_folder',
         'main', 'fmt', 'sha256', 'dense_sample', 'fixture_text'}
nodes = [n for n in tree.body if isinstance(n, ast.FunctionDef) and n.name in names]
ns = dict(itertools=itertools, heapq=heapq, argparse=argparse, pathlib=pathlib, Iterator=object,
          hashlib=hashlib, sys=sys)
module = ast.Module(body=[ast.ImportFrom(module='__future__', names=[ast.alias(name='annotations')], level=0), *nodes], type_ignores=[])
exec(compile(ast.fix_missing_locations(module), '<density>', 'exec'), ns)
grid = ns['dense_grid']
for base in ([0, 1, 2, 10, 100], [0, 1, 2], [0, 1000000000000000000]):
    for density in (1, 2, 10):
        actual = grid(base, density)
        assert set(base) <= set(actual)
        assert len(actual) == min(len(base) * density, max(base) - min(base) + 1)
        assert actual == sorted(set(actual))
assert grid([3], 10) == [3]
# Given all shipped families, when density is ten, then inputs include the base
# and each family grows tenfold unless its integer domain is exhausted.
rows = []
for line in Path('tests/fixtures/values.tsv').read_text().splitlines():
    if line.startswith('#') or line.startswith('function'):
        continue
    name, args, *_ = line.split('\t')
    rows.append((name, [ast.literal_eval(a) for a in args.split(';')]))
assert ns['densify'](rows, 1) is rows
expanded = ns['densify'](rows, 10)
assert expanded[:len(rows)] == rows
counts = Counter(name for name, _ in expanded)
for name in counts:
    base = [args for fn, args in rows if fn == name]
    target = len(base) * 10
    if all(len(args) == 1 and isinstance(args[0], int) for args in base):
        target = min(target, max(a[0] for a in base) - min(a[0] for a in base) + 1)
    assert counts[name] == target, (name, counts[name], target)
    assert len({repr(args) for fn, args in expanded if fn == name}) == counts[name]
# Given invalid density or an overlapping output, when parsed, then reject it
# before creating files, including paths that resolve through a symlink.
with tempfile.TemporaryDirectory() as temp:
    root = pathlib.Path(temp)
    ns['FIX'] = root / 'tests' / 'fixtures'
    ns['FIX'].mkdir(parents=True)
    alias = root / 'alias'
    alias.symlink_to(ns['FIX'], target_is_directory=True)
    parser = argparse.ArgumentParser()
    for density, out in [(0, None), (-1, None), (10, None), (10, ns['FIX']),
                         (10, ns['FIX'] / 'dense'), (10, root), (10, alias)]:
        try:
            ns['output_folder'](parser, density, out)
        except SystemExit as error:
            assert error.code == 2
        else:
            raise AssertionError((density, out))
    assert ns['output_folder'](parser, 1, None) == ns['FIX']
    assert ns['output_folder'](parser, 10, root / 'dense') == root / 'dense'
    linked = root / 'linked'
    linked.mkdir()
    (linked / 'values.tsv').symlink_to(ns['FIX'] / 'values.tsv')
    try:
        ns['output_folder'](parser, 10, linked)
    except SystemExit as error:
        assert error.code == 2
    else:
        raise AssertionError('linked fixture output accepted')
# Given reference rows, when the unchanged default writer serializes them, then
# fixture bytes match; dense writing sends every added row to the evaluator.
reference = Path('tests/fixtures/values.tsv').read_text()
# The default writer has no density metadata, even when the replay input does.
reference = ''.join(line for line in reference.splitlines(keepends=True)
                    if not line.startswith('# density:'))
outputs = {}
for line in reference.splitlines():
    if not line.startswith('#') and not line.startswith('function'):
        name, args, *result = line.split('\t')
        outputs[name, args] = tuple(result)
called = []
def evaluate(name, args):
    called.append((name, args))
    key = (name, ';'.join(ns['fmt'](a) for a in args))
    return outputs.get(key, ('-', '0', '-'))
ns.update(evaluate=evaluate, ROOT=Path.cwd(), VERSION=1, RULE_ROWS=[],
          platform=SimpleNamespace(python_version=lambda: reference.split('python ')[1].split(',')[0]),
          sympy=SimpleNamespace(__version__=reference.split('sympy ')[1].splitlines()[0]))
for name in ('combinatorial', 'elementary', 'partitions', 'primes', 'arithmetic',
             'transforms', 'recurrences'):
    ns['rows_' + name] = lambda: []
ns['rows_seed'] = lambda: rows
# Given the same evaluated rows, when serialized at either density, then only
# the explicit density metadata changes and every reference row stays exact.
date = reference.split('date ')[1].split(',')[0]
serialize = ns['fixture_text']
assert serialize(rows, date, 1) == reference
first, rest = reference.split('\n', 1)
assert serialize(rows, date, 10) == first + '\n# density: 10\n' + rest
with tempfile.TemporaryDirectory() as temp:
    ns['FIX'] = Path(temp) / 'fixtures'
    sys.argv = ['gen_fixtures.py', '--date', date]
    ns['main']()
    assert (ns['FIX'] / 'values.tsv').read_text() == reference
    before = (ns['FIX'] / 'values.tsv').read_bytes()
    manifest = (ns['FIX'] / 'MANIFEST').read_text().splitlines()
    original = Path('tests/fixtures/MANIFEST').read_text().splitlines()
    assert manifest[0] == original[0]
    digest = hashlib.sha256(reference.encode('utf-8')).hexdigest()
    assert manifest[1] == f'{digest}  {len(rows)}  tests/fixtures/values.tsv'
    assert manifest[2:] == original[2:]
    destination = Path(temp) / 'dense'
    sys.argv += ['--density', '10', '--out', str(destination)]
    called.clear()
    ns['main']()
    dense = (destination / 'values.tsv').read_text()
    assert '# density: 10\n' in dense
    assert '# Exact integers.' in dense
    assert len(called) == len(expanded)
    assert (ns['FIX'] / 'values.tsv').read_bytes() == before
    assert (ns['FIX'] / 'MANIFEST').read_text().splitlines() == manifest
readme = Path('tools/oracle/README.md').read_text()
assert '--density' in readme and '--out' in readme
";

#[test]
fn density_grids_preserve_points_and_scale_until_saturated() {
    common::replay("fibonacci", |c| fibonacci::<u128>(c.arg(0)));
    // Given integer grids, when density grows, then points stay unique and include the base.

    assert_density_script("");
}

#[test]
fn default_writer_accepts_density_marked_reference() {
    // Given a density header, when checking the default writer, then metadata is normalized.
    assert_density_script(
        r"
from pathlib import Path
read_text = Path.read_text
def density_reference(path, *args, **kwargs):
    text = read_text(path, *args, **kwargs)
    if path == Path('tests/fixtures/values.tsv'):
        first, rest = text.split('\n', 1)
        return first + '\n# density: 10\n' + rest
    return text
Path.read_text = density_reference
",
    );
}

fn assert_density_script(prefix: &str) {
    if !tool_present("python3", "--version") {
        return;
    }
    let output = Command::new("python3")
        .args(["-I", "-c", &format!("{prefix}\n{SCRIPT}")])
        .output()
        .expect("run grid regression");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}
