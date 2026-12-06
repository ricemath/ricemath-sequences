#!/usr/bin/env python3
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
import pathlib
import random
import sys

ROOT = pathlib.Path(__file__).resolve().parents[2]
DATE = "2026-12-06"
PER_FUNCTION = 6


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("--upstream-src", default=None, help="folder of the upstream code (route X)")
    opts = ap.parse_args()
    if opts.upstream_src:
        sys.path.insert(0, opts.upstream_src)
    sys.path.insert(0, str(ROOT / "tools" / "oracle"))
    import formulas as f  # noqa: PLC0415
    import gen_fixtures as g  # noqa: PLC0415

    try:
        import mpmath  # noqa: PLC0415

        mp_version = mpmath.__version__
    except ImportError:
        mp_version = "none"
    try:
        import sympy  # noqa: PLC0415

        upstream = sympy.__version__
    except ImportError:
        upstream = "none"

    rng = random.Random(20261206)
    r = rng.randint
    primes = [2, 3, 5, 101, 65537, 1000003, 2**31 - 1, 2**61 - 1, 18446744073709551557]

    def lst(n: int, lo: int = -9, hi: int = 9) -> list[int]:
        return [r(lo, hi) for _ in range(n)]

    def ints(a: list[int]) -> str:
        return "[" + ",".join(map(str, a)) + "]"

    def near(base: int) -> int:
        return base + r(-5000, 5000)

    def seqs(maker):
        for _ in range(40):
            yield maker(r(1, 18))

    def recurrence() -> list:
        order = r(1, 4)
        coeffs, init = lst(order, -3, 3), lst(order, -5, 5)
        seq = list(init)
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
        p, n = rng.choice(primes), r(2, 12)
        return [[r(0, p - 1) for _ in range(n)], p, n, 2 * n + 2]

    def big(lo: int, hi: int) -> int:
        return r(lo, hi)

    cand = {
        "fibonacci": lambda: [rng.choice([r(150, 186), r(187, 400), r(1000, 9000)])],
        "lucas": lambda: [rng.choice([r(150, 186), r(187, 400), r(1000, 9000)])],
        "fibonacci_into": lambda: [rng.choice([r(1, 190), r(191, 300)])],
        "fibonacci_index": lambda: [rng.choice([f.fib_o(r(2, 186)), f.fib_o(r(2, 186)) + 1, r(1, 2**128 - 1)])],
        "binomial": lambda: (lambda n: [n, r(0, n + 3)])(r(5, 140)),
        "catalan": lambda: [r(0, 140)],
        "bell": lambda: [r(0, 120)],
        "stirling2": lambda: (lambda n: [n, r(0, n + 2)])(r(3, 200)),
        "stirling1": lambda: (lambda n: [n, r(0, n + 2)])(r(3, 200)),
        "factorial": lambda: [r(0, 45)],
        "double_factorial": lambda: [r(0, 70)],
        "subfactorial": lambda: [r(0, 45)],
        "polygonal": lambda: [r(3, 40), r(0, 10**7)],
        "pyramidal": lambda: [r(3, 40), r(0, 10**5)],
        "polygonal_index": lambda: (lambda s, n, d: [s, f.polygonal_o(s, n)[0] + d])(r(3, 40), r(1, 10**6), r(0, 1)),
        "partitions_into": lambda: [r(1, 600)],
        "distinct_partitions_into": lambda: [r(1, 900)],
        "is_prime": lambda: [near(rng.choice([2**32, 2**53, 2**63, 2**64 - 10000]))],
        "next_prime": lambda: [near(rng.choice([2**32, 2**53, 2**63, 2**64 - 10000]))],
        "prev_prime": lambda: [near(rng.choice([2**32, 2**53, 2**63, 2**64 - 10000]))],
        "primes_into": lambda: [r(1, 3000)],
        "nth_prime": lambda: [r(1, 3000)],
        "totient": lambda: [big(1, 2**40)],
        "mobius": lambda: [big(1, 2**40)],
        "divisor_count": lambda: [big(1, 2**40)],
        "divisor_sigma": lambda: [r(0, 5), big(1, 2**40)],
        "omega": lambda: [big(1, 2**40)],
        "big_omega": lambda: [big(1, 2**40)],
        "binomial_transform": lambda: (lambda n: [lst(n, -50, 50), n])(r(1, 20)),
        "inverse_binomial_transform": lambda: (lambda n: [lst(n, -50, 50), n])(r(1, 20)),
        "mobius_transform": lambda: (lambda n: [lst(n, -50, 50), n])(r(1, 20)),
        "inverse_mobius_transform": lambda: (lambda n: [lst(n, -50, 50), n])(r(1, 20)),
        "euler_transform": lambda: (lambda n: [lst(n, 0, 5), n, n])(r(1, 20)),
        "inverse_euler_transform": lambda: (lambda n: [lst(n, 0, 5), n, n])(r(1, 20)),
        "berlekamp_massey": bm,
        "linear_recurrence_nth": rec_nth,
        "linear_recurrence_nth_mod": rec_mod,
        "guess_linear_recurrence": recurrence,
    }
    fixture = set()
    for line in (ROOT / "tests/fixtures/values.tsv").read_text().splitlines():
        if not line.startswith("#"):
            fixture.add(tuple(line.split("\t")[:2]))
    rows = []
    for name, make in cand.items():
        assert name in g.FUNCTIONS, name
        seen, kept = set(), 0
        for _ in range(400):
            args = make()
            text = ";".join(g.fmt(a) for a in args)
            if (name, text) in fixture or text in seen:
                continue
            seen.add(text)
            error, o, x = g.evaluate(name, args)
            rows.append(f"{name}\t{text}\t{error}\t{o}\t{x}")
            kept += 1
            if kept == PER_FUNCTION:
                break
        assert kept >= 3, f"{name}: fewer than 3 fresh points"
    out = ROOT / "tests/sverif/generated/fresh_points.tsv"
    out.parent.mkdir(parents=True, exist_ok=True)
    head = f"# generator: tools/sverif/fresh_points.py {DATE} mpmath {mp_version} upstream {upstream}"
    cols = "function\targs\terror\to\tx"
    out.write_text("\n".join([head, "# format of tests/fixtures/values.tsv; exact integers", cols, *rows]) + "\n")
    print(f"{len(rows)} rows written to {out.relative_to(ROOT)}")


if __name__ == "__main__":
    main()
