//! Density option and integer grid regression checks.
mod common;

use ricemath_sequences::fibonacci::fibonacci;
use std::process::Command;

#[test]
fn density_grids_preserve_points_and_scale_until_saturated() {
    common::replay("fibonacci", |c| fibonacci::<u128>(c.arg(0)));
    // Given integer grids, when density grows, then points stay unique and include the base.
    let script = r#"
import ast
import argparse
import heapq
import pathlib
import tempfile
from collections import Counter
from pathlib import Path
source = Path('tools/oracle/gen_fixtures.py').read_text()
tree = ast.parse(source)
names = {'dense_grid', 'dense_candidates', 'densify', 'lcg', 'output_folder'}
nodes = [n for n in tree.body if isinstance(n, ast.FunctionDef) and n.name in names]
ns = dict(heapq=heapq, argparse=argparse, pathlib=pathlib, Iterator=object)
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
readme = Path('tools/oracle/README.md').read_text()
assert '--density' in readme and '--out' in readme
"#;
    let output = Command::new("python3")
        .args(["-I", "-c", script])
        .output()
        .expect("run grid regression");
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
}
