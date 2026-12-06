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


def lst(n: int, lo: int = -9, hi: int = 9) -> list[int]:
    return [r(lo, hi) for _ in range(n)]


def recurrence() -> list:
    order = r(1, 4)
    coeffs, init = lst(order, -3, 3), lst(order, -5, 5)
    seq = init.copy()
    while len(seq) < 2 * order + r(0, 6):
        seq.append(sum(c * seq[-1 - i] for i, c in enumerate(coeffs)))
    return [seq, len(seq), 5 * len(seq) + 2]


def rec_nth() -> list:
    order = r(1, 4)
    return [lst(order, -3, 3), lst(order, -5, 5), r(0, 100), order]


def rec_mod() -> list:
    order = r(1, 4)
    return [lst(order, -3, 3), lst(order, -5, 5), r(0, 2**64 - 1), r(2, 2**61), 4 * order]


def bm() -> list:
    p, n = rng.choice(PRIMES), r(2, 12)
    return [[r(0, p - 1) for _ in range(n)], p, n, 2 * n + 2]


def fib_arg() -> list:
    return [rng.choice([r(150, 186), r(187, 400), r(1000, 9000)])]


def pair(lo: int, hi: int, extra: int) -> list:
    n = r(lo, hi)
    return [n, r(0, n + extra)]


def series(lo: int, hi: int, with_len: bool) -> list:
    n = r(1, 20)
    return [lst(n, lo, hi), n, n] if with_len else [lst(n, lo, hi), n]


def edge() -> list:
    return [rng.choice(EDGES) + r(-5000, 5000)]


def big() -> list:
    return [r(1, 2**40)]


def one(lo: int, hi: int):
    return lambda: [r(lo, hi)]


def candidates(f) -> dict:
    """Map each public function to a drawing function."""
    c = {
        "fibonacci": fib_arg,
        "lucas": fib_arg,
        "fibonacci_into": lambda: [rng.choice([r(1, 190), r(191, 300)])],
        "fibonacci_index": lambda: [rng.choice([f.fib_o(r(2, 186)), f.fib_o(r(2, 186)) + 1, r(1, 2**128 - 1)])],
        "binomial": lambda: pair(5, 140, 3),
        "stirling2": lambda: pair(3, 200, 2),
        "stirling1": lambda: pair(3, 200, 2),
        "catalan": one(0, 140),
        "bell": one(0, 120),
        "factorial": one(0, 45),
        "double_factorial": one(0, 70),
        "subfactorial": one(0, 45),
        "polygonal": lambda: [r(3, 40), r(0, 10**7)],
        "pyramidal": lambda: [r(3, 40), r(0, 10**5)],
        "partitions_into": one(1, 600),
        "distinct_partitions_into": one(1, 900),
        "primes_into": one(1, 3000),
        "nth_prime": one(1, 3000),
        "divisor_sigma": lambda: [r(0, 5), *big()],
        "berlekamp_massey": bm,
        "linear_recurrence_nth": rec_nth,
        "linear_recurrence_nth_mod": rec_mod,
        "guess_linear_recurrence": recurrence,
    }

    def polygonal_index() -> list:
        s = r(3, 40)
        return [s, f.polygonal_o(s, r(1, 10**6))[0] + r(0, 1)]

    c["polygonal_index"] = polygonal_index
    for name in ("is_prime", "next_prime", "prev_prime"):
        c[name] = edge
    for name in ("totient", "mobius", "divisor_count", "omega", "big_omega"):
        c[name] = big
    for name in ("binomial_transform", "inverse_binomial_transform", "mobius_transform", "inverse_mobius_transform"):
        c[name] = lambda: series(-50, 50, False)
    for name in ("euler_transform", "inverse_euler_transform"):
        c[name] = lambda: series(0, 5, True)
    return c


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


def draw(g, name: str, make, fixture: set) -> list[str]:
    seen: set[str] = set()
    rows: list[str] = []
    for _ in range(400):
        args = make()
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
    for name, make in candidates(f).items():
        assert name in g.FUNCTIONS, name
        rows += draw(g, name, make, fixture)
    out = ROOT / "tests/sverif/generated/fresh_points.tsv"
    out.parent.mkdir(parents=True, exist_ok=True)
    head = f"# generator: tools/sverif/fresh_points.py {DATE} mpmath {version('mpmath')} upstream {version('sympy')}"
    cols = "function\targs\terror\to\tx"
    out.write_text("\n".join([head, "# format of tests/fixtures/values.tsv; exact integers", cols, *rows]) + "\n")
    print(f"{len(rows)} rows written to {out.relative_to(ROOT)}")


if __name__ == "__main__":
    main()
