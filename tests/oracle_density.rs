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
from pathlib import Path
source = Path('tools/oracle/gen_fixtures.py').read_text()
tree = ast.parse(source)
node = next(n for n in tree.body if isinstance(n, ast.FunctionDef) and n.name == 'dense_grid')
ns = {}
exec(compile(ast.Module(body=[node], type_ignores=[]), '<grid>', 'exec'), ns)
grid = ns['dense_grid']
for base in ([0, 1, 2, 10, 100], [0, 1, 2], [0, 1000000000000000000]):
    for density in (1, 2, 10):
        actual = grid(base, density)
        assert set(base) <= set(actual)
        assert len(actual) == min(len(base) * density, max(base) - min(base) + 1)
        assert actual == sorted(set(actual))
assert grid([3], 10) == [3]
"#;
    let output = Command::new("python3")
        .args(["-I", "-c", script])
        .output()
        .expect("run grid regression");
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
}
