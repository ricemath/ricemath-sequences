# tools/oracle

Python tools that make the fixture. They need sympy (system Python is enough; no virtual
environment). The gate does not run them; it checks their output with `tools/check_fixtures.py`.

| File | Job |
|---|---|
| `formulas.py` | The only oracle text: route O (the definition in exact Python integers; for the rule-overflow functions it follows the stated rule of the crate), route S (a second exact route), route X (sympy), and the input checks of each function in the order of the stub docs. |
| `gen_fixtures.py` | Writes `tests/fixtures/values.tsv` and `MANIFEST`. It stops when routes O and S differ (except a stated rule overflow, which it lists), or when route X differs from route O. |

Run from the repository root (about 10 seconds):

```
nice -n 10 python3 -I tools/oracle/gen_fixtures.py --date YYYY-MM-DD
python3 -I tools/check_fixtures.py
```

A change of `formulas.py` or `gen_fixtures.py` changes their sha256 in `MANIFEST`, so the gate fails
until the generator is run again. Function rows do not run it and do not edit this directory.

`--density K` (a positive integer, default 1) retains the original rows and adds integer grid points or deterministic sequence samples up to K times the rows per function, stopping when a finite grid is exhausted; dense headers state the density and every row uses the same exact oracle checks.
For K > 1, `--out DIR` is required and must be separate from `tests/fixtures/`, for example `nice -n 10 python3 -I tools/oracle/gen_fixtures.py --date YYYY-MM-DD --density 10 --out /tmp/sequences-dense`; the default command and output stay unchanged.
