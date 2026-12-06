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
import random
import sys

ROOT = pathlib.Path(__file__).resolve().parents[2]
DATE = "2026-12-06"
PER_FUNCTION = 6
rng = random.Random(20261206)
r = rng.randint
PRIMES = [2, 3, 5, 101, 65537, 1000003, 2**31 - 1, 2**61 - 1, 18446744073709551557]
EDGES = [2**32, 2**53, 2**63, 2**64 - 10000]

# name -> (kind, numbers...); `mk` turns a spec into one argument list.
SPECS = {
    "fibonacci": ("fib",), "lucas": ("fib",), "fibonacci_into": ("ints", (1, 300)),
    "fibonacci_index": ("fibidx",), "binomial": ("pair", 5, 140, 3),
    "stirling2": ("pair", 3, 200, 2), "stirling1": ("pair", 3, 200, 2),
    "catalan": ("ints", (0, 140)), "bell": ("ints", (0, 120)), "factorial": ("ints", (0, 45)),
    "double_factorial": ("ints", (0, 70)), "subfactorial": ("ints", (0, 45)),
    "polygonal": ("ints", (3, 40), (0, 10**7)), "pyramidal": ("ints", (3, 40), (0, 10**5)),
    "polygonal_index": ("polyidx",), "partitions_into": ("ints", (1, 600)),
    "distinct_partitions_into": ("ints", (1, 900)), "primes_into": ("ints", (1, 3000)),
    "nth_prime": ("ints", (1, 3000)), "divisor_sigma": ("ints", (0, 5), (1, 2**40)),
    "berlekamp_massey": ("bm",), "linear_recurrence_nth": ("rec_nth",),
    "linear_recurrence_nth_mod": ("rec_mod",), "guess_linear_recurrence": ("guess",),
    **dict.fromkeys(("is_prime", "next_prime", "prev_prime"), ("edge",)),
    **dict.fromkeys(("totient", "mobius", "divisor_count", "omega", "big_omega"), ("ints", (1, 2**40))),
    **dict.fromkeys(
        ("binomial_transform", "inverse_binomial_transform", "mobius_transform", "inverse_mobius_transform"),
        ("series", -50, 50, False),
    ),
    **dict.fromkeys(("euler_transform", "inverse_euler_transform"), ("series", 0, 5, True)),
}


def mk(f, spec: tuple) -> list:
    """Draw the arguments of one call: inside the range, near range ends, around regime changes."""
    kind, *a = spec
    order = r(1, 4)
    small = [r(-3, 3) for _ in range(order)]
    init = [r(-5, 5) for _ in range(order)]
    n = r(1, 20)
    if kind == "ints":  # one integer per (lo, hi) pair
        return [r(lo, hi) for lo, hi in a]
    if kind == "pair":  # n in [lo, hi], k in [0, n + extra]
        m = r(a[0], a[1])
        return [m, r(0, m + a[2])]
    if kind == "edge":  # near a 32/64-bit range end
        return [rng.choice(EDGES) + r(-5000, 5000)]
    if kind == "fib":  # around the u128 limit of F(186)
        return [rng.choice([r(150, 186), r(187, 400), r(1000, 9000)])]
    if kind == "fibidx":
        return [rng.choice([f.fib_o(r(2, 186)), f.fib_o(r(2, 186)) + 1, r(1, 2**128 - 1)])]
    if kind == "polyidx":
        s = r(3, 40)
        return [s, f.polygonal_o(s, r(1, 10**6))[0] + r(0, 1)]
    if kind == "series":  # lo, hi, with_len
        data = [r(a[0], a[1]) for _ in range(n)]
        return [data, n, n] if a[2] else [data, n]
    if kind == "rec_nth":
        return [small, init, r(0, 100), order]
    if kind == "rec_mod":
        return [small, init, r(0, 2**64 - 1), r(2, 2**61), 4 * order]
    if kind == "bm":
        p, m = rng.choice(PRIMES), r(2, 12)
        return [[r(0, p - 1) for _ in range(m)], p, m, 2 * m + 2]
    seq = init.copy()  # "guess": terms of a known recurrence
    while len(seq) < 2 * order + r(0, 6):
        seq.append(sum(c * seq[-1 - i] for i, c in enumerate(small)))
    return [seq, len(seq), 5 * len(seq) + 2]


def version(name: str) -> str:
    try:
        return importlib.import_module(name).__version__
    except ImportError:
        return "none"


def fixture_keys() -> set:
    keys = set()
    for line in (ROOT / "tests/fixtures/values.tsv").read_text().splitlines():
        if not line.startswith("#"):
            keys.add(tuple(line.split("\t")[:2]))
    return keys


def draw(g, f, name: str, spec: tuple, fixture: set) -> list[str]:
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


def main() -> None:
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
        rows += draw(g, f, name, spec, fixture)
    out = ROOT / "tests/sverif/generated/fresh_points.tsv"
    out.parent.mkdir(parents=True, exist_ok=True)
    head = f"# generator: tools/sverif/fresh_points.py {DATE} mpmath {version('mpmath')} upstream {version('sympy')}"
    cols = "function\targs\terror\to\tx"
    out.write_text("\n".join([head, "# format of tests/fixtures/values.tsv; exact integers", cols, *rows]) + "\n")
    print(f"{len(rows)} rows written to {out.relative_to(ROOT)}")


if __name__ == "__main__":
    main()
