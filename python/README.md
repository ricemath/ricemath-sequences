# pyrmsequences

Exact integer sequences for Python over the C library of the Rust crate
`ricemath-sequences`. The platform wheel holds the C library; the package uses
only the standard library (ctypes).

```sh
pip install pyrmsequences
```

```python
import pyrmsequences

print(pyrmsequences.fibonacci(10))
```

See `docs/python.md` of the repository for every function and error.
