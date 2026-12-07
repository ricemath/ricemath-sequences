"""Fresh oracle points for SVERIF (fixture generator, like tools/oracle/).

Run: python3 -I tools/sverif/fresh_points.py [--upstream-src PATH]
It draws, for each of the 38 public functions, inputs that are not in tests/fixtures/values.tsv
(compared as text: every argument is an exact integer, so there is no float rounding), asks
the oracle (tools/oracle/gen_fixtures.py `evaluate`, routes O and S, route X where it exists)
and writes tests/sverif/generated/fresh_points.tsv in the format of values.tsv.
The crate is integer-only: its values are exact integers, written in full (not 17 digits).
"""
from __future__ import annotations

import argparse
import importlib
import pathlib
import sys
from typing import TYPE_CHECKING, TypeVar

if TYPE_CHECKING:
    from types import ModuleType

T = TypeVar("T")
ROOT = pathlib.Path(__file__).resolve().parents[2]
DATE = "2026-12-06"
PER_FUNCTION = 6


class Rng:
    """A small deterministic generator (64-bit xorshift), so a run is repeatable."""

    def __init__(self, seed: int) -> None:
        """Start from a seed."""
        self.state = seed

    def next(self) -> int:
        """Return the next 64-bit number."""
        x = self.state
        x ^= (x << 13) & (2**64 - 1)
        x ^= x >> 7
        x ^= (x << 17) & (2**64 - 1)
        self.state = x
        return x

    def randint(self, lo: int, hi: int) -> int:
        """Return an integer in [lo, hi]."""
        wide = self.next() << 64 | self.next()
        return lo + wide % (hi - lo + 1)

    def choice(self, items: list[T]) -> T:
        """Return one item."""
        return items[self.randint(0, len(items) - 1)]


rng = Rng(20261206)
r = rng.randint
PRIMES = [2, 3, 5, 101, 65537, 1000003, 2**31 - 1, 2**61 - 1, 18446744073709551557]
EDGES = [2**32, 2**53, 2**63, 2**64 - 10000]

# name -> (kind, numbers...); `mk` turns a spec into one argument list.
SPECS = {
    "fibonacci": ("fib",), "lucas": ("fib",), "fibonacci_into": ("ints", (1, 300)),
    "fibonacci_index": ("fibidx",), "binomial": ("pair", 5, 140, 3),
    "stirling2": ("pair", 3, 200, 2), "stirling1": ("pair", 3, 200, 2),
    "catalan": ("ints", (0, 400)), "bell": ("ints", (0, 400)), "factorial": ("ints", (0, 400)),
    "double_factorial": ("ints", (0, 400)), "subfactorial": ("ints", (0, 400)),
    "polygonal": ("ints", (3, 40), (0, 10**7)), "pyramidal": ("ints", (3, 40), (0, 10**5)),
    "polygonal_index": ("polyidx",), "partitions_into": ("ints", (1, 600)),
    "distinct_partitions_into": ("ints", (1, 900)), "primes_into": ("ints", (1, 3000)),
    "nth_prime": ("ints", (1, 3000)), "divisor_sigma": ("ints", (0, 5), (1, 2**40)),
    "berlekamp_massey": ("bm",), "linear_recurrence_nth": ("rec_nth",),
    "linear_recurrence_nth_mod": ("rec_mod",), "guess_linear_recurrence": ("guess",),
    **dict.fromkeys(("is_prime", "next_prime", "prev_prime"), ("edge",)),
    **dict.fromkeys(
        ("totient", "mobius", "divisor_count", "omega", "big_omega"), ("ints", (1, 2**40)),
    ),
    **dict.fromkeys(
        ("binomial_transform", "inverse_binomial_transform", "mobius_transform",
         "inverse_mobius_transform"),
        ("series", -50, 50, False),
    ),
    **dict.fromkeys(("euler_transform", "inverse_euler_transform"), ("series", 0, 5, True)),
}


def _recurrence(kind: str, rg: Rng = rng, mod: int = 0, n: int = -1) -> list:
    """Arguments of the linear-recurrence functions (mod: the modulus or prime; n: the index)."""
    r = rg.randint
    order = r(1, 4)
    small = [r(-3, 3) for _ in range(order)]
    init = [r(-5, 5) for _ in range(order)]
    if kind == "rec_nth":
        return [small, init, r(0, 100), order]
    if kind == "rec_mod":
        mod = mod or r(2, 2**61)  # coefficients and start values are residues below the modulus
        n = n if n >= 0 else r(0, 2**64 - 1)
        return [[c % mod for c in small], [v % mod for v in init], n, mod, 4 * order]
    if kind == "bm":
        p: int = mod or rg.choice(PRIMES)
        seq = [r(0, p - 1) for _ in range(order)]  # a known recurrence, so 2L <= len holds
        coef = [r(0, p - 1) for _ in range(order)]
        for _ in range(order + r(0, 4)):
            seq.append(sum(c * seq[-1 - i] for i, c in enumerate(coef)) % p)
        return [seq, p, len(seq), 2 * len(seq) + 2]
    seq = init.copy()  # "guess": terms of a known recurrence
    while len(seq) < 2 * order + r(0, 6):
        seq.append(sum(c * seq[-1 - i] for i, c in enumerate(small)))
    return [seq, len(seq), 5 * len(seq) + 2]


def _series(a: list) -> list:
    """Arguments of a transform: lo, hi, with_len."""
    n = r(1, 20)
    data = [r(a[0], a[1]) for _ in range(n)]
    return [data, n, n] if a[2] else [data, n]


def _pair(a: list) -> list:
    """Arguments n in [lo, hi], k in [0, n + extra]."""
    m = r(a[0], a[1])
    return [m, r(0, m + a[2])]


def _fib_index(f: ModuleType) -> list:
    """Argument of fibonacci_index: a Fibonacci number, its neighbour, or a wide integer."""
    return [rng.choice([f.fib_o(r(2, 186)), f.fib_o(r(2, 186)) + 1, r(1, 2**128 - 1)])]


def _poly_index(f: ModuleType) -> list:
    """Arguments of polygonal_index: a polygonal number or its successor."""
    s = r(3, 40)
    return [s, f.polygonal_o(s, r(1, 10**6))[0] + r(0, 1)]


def mk(f: ModuleType, spec: tuple) -> list:
    """Draw the arguments of one call: inside the range, near range ends, around regime changes."""
    kind, *a = spec
    simple = {
        "ints": lambda: [r(lo, hi) for lo, hi in a],
        "pair": lambda: _pair(a),
        "edge": lambda: [rng.choice(EDGES) + r(-5000, 5000)],  # near a 32/64-bit range end
        "fib": lambda: [rng.choice([r(150, 186), r(187, 400), r(1000, 9000)])],  # u128 limit
        "fibidx": lambda: _fib_index(f),
        "polyidx": lambda: _poly_index(f),
        "series": lambda: _series(a),
    }
    if kind in simple:
        return simple[kind]()
    return _recurrence(kind)


def version(name: str) -> str:
    """Version of a module, or none."""
    try:
        return importlib.import_module(name).__version__
    except ImportError:
        return "none"


def fixture_keys() -> set:
    """Return the (function, args) pairs of tests/fixtures/values.tsv."""
    keys = set()
    for line in (ROOT / "tests/fixtures/values.tsv").read_text().splitlines():
        if not line.startswith("#"):
            keys.add(tuple(line.split("\t")[:2]))
    return keys


def draw(g: ModuleType, f: ModuleType, name: str, spec: tuple, fixture: set) -> list[str]:
    """Draw up to PER_FUNCTION fresh rows of one function."""
    seen: set[str] = set()
    rows: list[str] = []
    for _ in range(400):
        args = mk(f, spec)
        text = ";".join(g.fmt(a) for a in args)
        if (name, text) in fixture or text in seen:
            continue
        seen.add(text)
        error, o, x = g.evaluate(name, args)
        rows.append(f"{name}\t{text}\t{error}\t{o}\t{x}")
        if len(rows) == PER_FUNCTION:
            break
    assert len(rows) >= 3, f"{name}: fewer than 3 fresh points"
    return rows


# Families with one integer argument whose value outgrows u64 and u128: name -> scan end.
LIMIT_SCAN = {
    "fibonacci": 400, "lucas": 400, "bell": 400, "catalan": 400, "factorial": 400,
    "double_factorial": 400, "subfactorial": 400,
}
# Two-argument families that need extra successful rows: name -> (n_lo, n_hi, k_extra).
MAIN_PAIRS = {"binomial": (5, 60, 3), "stirling1": (3, 30, 2), "stirling2": (3, 30, 2)}
U64 = 2**64 - 1
# Sample sizes of docs/sverif/dod.md (D2.3, D2.18, D2.20, D3.15, D1.16). A second generator,
# so the rows drawn before these sizes were added stay the same.
extra = Rng(20261207)
BINOMIAL_PAIRS = 20  # D2.3: at least 20 binomial pairs that are not fixture rows
PRIME_PREFIX = 100000  # D1.16: one long prime prefix
# Composite moduli below 2^64: 2^64 - 1 = 3*5*17*257*641*65537*6700417, a power of two, 10^18.
COMPOSITE_MODS = [2**64 - 1, 2**63, 10**18]
# Indices near the top of u64.
HIGH_INDICES = [2**64 - 1, 2**64 - 2, 2**63 + 1]


def _big_primes() -> list[int]:
    """Primes p with 2^63 < p < 2^64 (sympy), for berlekamp_massey."""
    sympy = importlib.import_module("sympy")
    return [sympy.nextprime(2**63), sympy.prevprime(2**64), sympy.prevprime(2**63 + 2**62)]


def _sized(name: str) -> list[list]:
    """Extra argument lists that reach the sample sizes."""
    if name == "binomial":
        out = []
        for _ in range(BINOMIAL_PAIRS):
            m = extra.randint(5, 140)
            out.append([m, extra.randint(0, m + 3)])
        return out
    if name == "berlekamp_massey":
        return [_recurrence("bm", extra, p) for p in _big_primes()]
    if name == "linear_recurrence_nth_mod":
        pairs = zip(COMPOSITE_MODS, HIGH_INDICES, strict=True)
        return [_recurrence("rec_mod", extra, m, n) for m, n in pairs]
    if name == "primes_into":
        return [[PRIME_PREFIX]]
    return []


def _row(g: ModuleType, name: str, args: list, fixture: set, seen: set) -> str | None:
    """Return one oracle row, or None when it is a fixture row or a repeat."""
    text = ";".join(g.fmt(a) for a in args)
    if (name, text) in fixture or (name, text) in seen:
        return None
    seen.add((name, text))
    error, o, x = g.evaluate(name, args)
    return f"{name}\t{text}\t{error}\t{o}\t{x}"


def boundaries(g: ModuleType, name: str, top: int) -> tuple[int, int]:
    """Largest n whose value fits u64 and largest n whose value fits u128 (oracle scan)."""
    n64 = n128 = 0
    for n in range(top + 1):
        error, o, _ = g.evaluate(name, [n])
        if error == "-":
            n128 = n
            if int(o) <= U64:
                n64 = n
    return n64, n128


def _candidates(g: ModuleType, name: str) -> list[list]:
    """Argument lists: main-range samples and boundary neighbours (n - 1 .. n + 2)."""
    if name in LIMIT_SCAN:
        n64, n128 = boundaries(g, name, LIMIT_SCAN[name])
        ns = [*(r(2, n64) for _ in range(3)), *(r(n64 + 1, n128) for _ in range(3))]
        for edge in (n64, n128):
            ns += [edge - 1, edge, edge + 1, edge + 2]
        return [[n] for n in (*ns, r(n128 + 1, n128 + 200))]
    if name in MAIN_PAIRS:
        lo, hi, extra = MAIN_PAIRS[name]
        out = []
        for _ in range(4):
            m = r(lo, hi)
            out.append([m, r(1, m + extra)])
        return out
    if name == "fibonacci_into":
        return [[n] for n in (1, 2, 90, 100, 150, 186, 187)]
    return []


def stratified(g: ModuleType, name: str, fixture: set, seen: set) -> list[str]:
    """Main-range rows and boundary neighbours of both widths."""
    rows = (_row(g, name, a, fixture, seen) for a in (*_candidates(g, name), *_sized(name)))
    return [row for row in rows if row]


def main() -> None:
    """Write tests/sverif/generated/fresh_points.tsv."""
    ap = argparse.ArgumentParser()
    ap.add_argument("--upstream-src", default=None, help="folder of the upstream code (route X)")
    opts = ap.parse_args()
    if opts.upstream_src:
        sys.path.insert(0, opts.upstream_src)
    sys.path.insert(0, str(ROOT / "tools" / "oracle"))
    f = importlib.import_module("formulas")
    g = importlib.import_module("gen_fixtures")
    fixture = fixture_keys()
    rows: list[str] = []
    for name, spec in SPECS.items():
        assert name in g.FUNCTIONS, name
        part = draw(g, f, name, spec, fixture)
        seen = {(name, row.split("\t")[1]) for row in part}
        rows += part + stratified(g, name, fixture, seen)
    out = ROOT / "tests/sverif/generated/fresh_points.tsv"
    out.parent.mkdir(parents=True, exist_ok=True)
    head = (f"# generator: tools/sverif/fresh_points.py {DATE} mpmath {version('mpmath')} "
            f"upstream {version('sympy')}")
    cols = "function\targs\terror\to\tx"
    note = "# format of tests/fixtures/values.tsv; exact integers"
    out.write_text("\n".join([head, note, cols, *rows]) + "\n")
    print(f"{len(rows)} rows written to {out.relative_to(ROOT)}")


if __name__ == "__main__":
    main()
