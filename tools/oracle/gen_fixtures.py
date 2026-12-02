"""Write tests/fixtures/values.tsv and tests/fixtures/MANIFEST of ricemath-sequences.

Run from anywhere: nice -n 10 python3 -I tools/oracle/gen_fixtures.py --date YYYY-MM-DD

Each row is computed by route O and route S of tools/oracle/formulas.py; the generator stops when
they differ (a value, or an error token). Route X (sympy) must agree with route O where it has a
value; its value is the x column. Every value is an exact integer: there is no tolerance.
"""

from __future__ import annotations

import argparse
import hashlib
import heapq
import importlib
import itertools
import pathlib
import platform
import sys
from collections.abc import Callable, Iterator

import sympy
from sympy.functions.combinatorial.numbers import partition, stirling

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
f = importlib.import_module("formulas")

ROOT = pathlib.Path(__file__).resolve().parents[2]
FIX = ROOT / "tests" / "fixtures"
VERSION = 1
U64 = f.U64
U128 = f.U128

Fn = Callable[..., list]


def guard(o: Fn, sympy_fn: Callable[..., object]) -> Fn:
    """Route X: the refusals of route O, then the sympy value with the u128 rule."""

    def run(*args: object) -> list:
        o(*args)
        v = sympy_fn(*args)
        if isinstance(v, list):
            return [[f.u128(int(e)) for e in v]]
        if isinstance(v, bool):
            return [v]
        return [f.u128(int(v))]

    return run


def x_signed(o: Fn, sympy_fn: Callable[..., object]) -> Fn:
    """Route X of a function with a signed or small result (no u128 rule)."""

    def run(*args: object) -> list:
        o(*args)
        return [int(sympy_fn(*args))]

    return run


def pick(o: Fn, small: Callable[..., bool], sympy_fn: Callable[..., object]) -> Fn | None:
    """Route X only on the rows where small(args) holds (sympy is slow elsewhere)."""
    x = guard(o, sympy_fn)

    def run(*args: object) -> list:
        if not small(*args):
            raise LookupError
        return x(*args)

    return run


def is_prime_o(n: int) -> list:
    """Route O of is_prime."""
    return [f.is_prime_o(n)]


def is_prime_s(n: int) -> list:
    """Route S of is_prime."""
    return [f.is_prime_s(n)]


FUNCTIONS: dict[str, tuple[Fn, Fn, Fn | None]] = {
    "fibonacci": (f.fibonacci_o, f.fibonacci_s,
                  pick(f.fibonacci_o, lambda n: n <= 1000, sympy.fibonacci)),
    "lucas": (f.lucas_o, f.lucas_s, pick(f.lucas_o, lambda n: n <= 1000, sympy.lucas)),
    "fibonacci_into": (f.fibonacci_into_o, f.fibonacci_into_s,
                       guard(f.fibonacci_into_o,
                             lambda n: [sympy.fibonacci(i) for i in range(n)])),
    "fibonacci_index": (f.fibonacci_index_o, f.fibonacci_index_s, None),
    "binomial": (f.binomial_o, f.binomial_s, guard(f.binomial_o, sympy.binomial)),
    "catalan": (f.catalan_o, f.catalan_s, pick(f.catalan_o, lambda n: n <= 1000, sympy.catalan)),
    "bell": (f.bell_o, f.bell_s, pick(f.bell_o, lambda n: n <= 1000, sympy.bell)),
    "stirling2": (f.stirling2_o, f.stirling2_s,
                  pick(f.stirling2_o, lambda n, _k: n <= 300,
                       lambda n, k: stirling(n, k, kind=2))),
    "stirling1": (f.stirling1_o, f.stirling1_s,
                  pick(f.stirling1_o, lambda n, _k: n <= 300,
                       lambda n, k: stirling(n, k, kind=1, signed=False))),
    "factorial": (f.factorial_o, f.factorial_s,
                  pick(f.factorial_o, lambda n: n <= 1000, sympy.factorial)),
    "double_factorial": (f.double_factorial_o, f.double_factorial_s,
                         pick(f.double_factorial_o, lambda n: n <= 1000, sympy.factorial2)),
    "subfactorial": (f.subfactorial_o, f.subfactorial_s,
                     pick(f.subfactorial_o, lambda n: n <= 1000, sympy.subfactorial)),
    "polygonal": (f.polygonal_o, f.polygonal_s, None),
    "pyramidal": (f.pyramidal_o, f.pyramidal_s, None),
    "polygonal_index": (f.polygonal_index_o, f.polygonal_index_s, None),
    "partitions_into": (f.partitions_into_o, f.partitions_into_s,
                        guard(f.partitions_into_o, lambda n: [partition(i) for i in range(n)])),
    "distinct_partitions_into": (f.distinct_partitions_into_o, f.distinct_partitions_into_s,
                                 None),
    "is_prime": (is_prime_o, is_prime_s, guard(is_prime_o, lambda n: bool(sympy.isprime(n)))),
    "next_prime": (f.next_prime_o, f.next_prime_s, None),
    "prev_prime": (f.prev_prime_o, f.prev_prime_s, None),
    "primes_into": (f.primes_into_o, f.primes_into_s, None),
    "nth_prime": (f.nth_prime_o, f.nth_prime_s, None),
    "totient": (f.totient_o, f.totient_s, x_signed(f.totient_o, sympy.totient)),
    "mobius": (f.mobius_o, f.mobius_s, x_signed(f.mobius_o, sympy.mobius)),
    "divisor_count": (f.divisor_count_o, f.divisor_count_s,
                      x_signed(f.divisor_count_o, sympy.divisor_count)),
    "divisor_sigma": (f.divisor_sigma_o, f.divisor_sigma_s,
                      guard(f.divisor_sigma_o, lambda k, n: sympy.divisor_sigma(n, k))),
    "omega": (f.omega_o, f.omega_s, None),
    "big_omega": (f.big_omega_o, f.big_omega_s, None),
    "binomial_transform": (f.binomial_transform_o, f.binomial_transform_s, None),
    "inverse_binomial_transform": (f.inverse_binomial_transform_o,
                                   f.inverse_binomial_transform_s, None),
    "mobius_transform": (f.mobius_transform_o, f.mobius_transform_s, None),
    "inverse_mobius_transform": (f.inverse_mobius_transform_o, f.inverse_mobius_transform_s,
                                 None),
    "euler_transform": (f.euler_transform_o, f.euler_transform_s, None),
    "inverse_euler_transform": (f.inverse_euler_transform_o, f.inverse_euler_transform_s, None),
    "berlekamp_massey": (f.berlekamp_massey_o, f.berlekamp_massey_s, None),
    "linear_recurrence_nth": (f.linear_recurrence_nth_o, f.linear_recurrence_nth_s,
                              f.linear_recurrence_nth_x),
    "linear_recurrence_nth_mod": (f.linear_recurrence_nth_mod_o, f.linear_recurrence_nth_mod_s,
                                  None),
    "guess_linear_recurrence": (f.guess_linear_recurrence_o, f.guess_linear_recurrence_mirror,
                                f.guess_linear_recurrence_x),
}


# Functions whose overflow rule names intermediate values (checked i128 steps in a stated
# order). One route follows the rule (route O of the transforms and recurrence terms, route S
# of the guess: the method of the crate); the other route computes the exact value. A row
# where the rule gives Overflow and the exact value fits is a rule overflow (error Overflow,
# listed in the run output).
RULE_OVERFLOW = {"binomial_transform", "inverse_binomial_transform", "mobius_transform",
                 "euler_transform", "inverse_euler_transform", "linear_recurrence_nth",
                 "guess_linear_recurrence"}
RULE_ROWS: list[str] = []


def lcg(seed: int, count: int, lo: int, hi: int) -> list[int]:
    """Return count deterministic pseudo-random integers in [lo, hi] (a fixed LCG)."""
    out, x = [], seed
    for _ in range(count):
        x = (6364136223846793005 * x + 1442695040888963407) % (1 << 64)
        out.append(lo + (x >> 11) % (hi - lo + 1))
    return out


def fib_list(count: int) -> list[int]:
    """Return F(0), ..., F(count - 1)."""
    out, a, b = [], 0, 1
    for _ in range(count):
        out.append(a)
        a, b = b, a + b
    return out


def rows_seed() -> list[tuple[str, list]]:
    """Rows of the seed functions (fibonacci module)."""
    rows: list[tuple[str, list]] = []
    for n in [*range(201), 1000, 4294967295]:
        rows.append(("fibonacci", [n]))
        rows.append(("lucas", [n]))
    rows += [("fibonacci_into", [n]) for n in (0, 1, 2, 10, 93, 94, 95, 186, 187, 188)]
    fibs = fib_list(187)
    xs = sorted({*fibs[:30], fibs[93], fibs[94], fibs[150], fibs[185], fibs[186],
                 fibs[93] + 1, fibs[186] - 1, fibs[186] + 1, 4, 6, 145, 1 << 127, U128,
                 U64})
    rows += [("fibonacci_index", [x]) for x in xs]
    return rows


def rows_combinatorial() -> list[tuple[str, list]]:
    """Rows of the combinatorial module."""
    rows: list[tuple[str, list]] = []
    rows += [("binomial", [n, k]) for n in range(13) for k in range(n + 2)]
    big = [(5, 7), (62, 31), (66, 33), (67, 33), (68, 34), (100, 50), (127, 63), (128, 64),
           (130, 65), (131, 65), (132, 66), (10**18, 2), (U64, 0), (U64, 1), (U64, 2),
           (U64, 3), (U64, U64 - 1), (U64, U64), (1 << 40, 3), (1 << 32, 4), (1000, 3),
           (1000, 997), (200, 20)]
    rows += [("binomial", [n, k]) for n, k in big]
    rows += [("catalan", [n]) for n in [*range(81), 1000, 4294967295]]
    rows += [("bell", [n]) for n in [*range(61), 1000, 4294967295]]
    for name in ("stirling2", "stirling1"):
        rows += [(name, [n, k]) for n in range(13) for k in range(n + 2)]
        big = [(100, 1), (100, 2), (100, 99), (100, 98), (129, 2), (130, 2), (200, 199),
               (200, 190), (300, 298), (1000, 999), (1000, 998), (65535, 65534), (65535, 1),
               (65535, 65535), (65536, 1), (4294967295, 1), (36, 1), (35, 1), (34, 1), (40, 5),
               (50, 25), (30, 10), (258, 130), (130, 3)]
        rows += [(name, [n, k]) for n, k in big]
    return rows


def rows_elementary() -> list[tuple[str, list]]:
    """Rows of the elementary module."""
    rows: list[tuple[str, list]] = []
    rows += [("factorial", [n]) for n in [*range(41), 1000, 4294967295]]
    rows += [("double_factorial", [n]) for n in [*range(71), 1000, 4294967295]]
    rows += [("subfactorial", [n]) for n in [*range(41), 1000, 4294967295]]
    ss = [0, 1, 2, 3, 4, 5, 6, 10, 1000, 4294967295]
    ns = [0, 1, 2, 3, 10, 10**6, 1 << 32, 6074000999, 6074001000, 1 << 33, U64]
    rows += [("polygonal", [s, n]) for s in ss for n in ns]
    rows += [("pyramidal", [s, n]) for s in ss for n in ns]
    for s in ss:
        xs = {0, 1, 2, U64}
        if s >= 3:
            for n in (1, 2, 3, 10, 1000, 10**6):
                v = f.polygonal_o(s, n)[0]
                if v <= U64:
                    xs |= {v - 1, v, v + 1}
        rows += [("polygonal_index", [s, x]) for x in sorted(xs)]
    return rows


def rows_partitions() -> list[tuple[str, list]]:
    """Rows of the partitions module, with the lengths at the u64 and u128 limits."""
    rows: list[tuple[str, list]] = []
    size = 3000
    p = [1] + [0] * (size - 1)
    q = [1] + [0] * (size - 1)
    for k in range(1, size):
        for i in range(k, size):
            p[i] += p[i - k]
        for i in range(size - 1, k - 1, -1):
            q[i] += q[i - k]
    for name, seq in (("partitions_into", p), ("distinct_partitions_into", q)):
        n64 = next(i for i, v in enumerate(seq) if v > U64)
        n128 = next(i for i, v in enumerate(seq) if v > U128)
        lengths = {0, 1, 2, 10, 100, n64, n64 + 1, n128, n128 + 1}
        rows += [(name, [length]) for length in sorted(lengths)]
    return rows


def rows_primes() -> list[tuple[str, list]]:
    """Rows of the primes module."""
    rows: list[tuple[str, list]] = []
    big = [(1 << 61) - 1, U64 - 58, U64, 3215031751, 561, 4294967297, (2**32 - 5) ** 2,
           3825123056546413051, 318665857834031151167461, 10**18 + 9, 10**18 + 7,
           999999999999999989, (1 << 32) - 5, (1 << 31) - 1, 2**62 + 135]
    rows += [("is_prime", [n]) for n in [*range(201), *[b for b in big if b <= U64]]]
    for n in (0, 1, 2, 3, 4, 100, 1 << 32, (1 << 61) - 2, U64 - 59, U64 - 58, U64):
        rows.append(("next_prime", [n]))
    for n in (0, 1, 2, 3, 4, 100, 1 << 32, 1 << 61, U64):
        rows.append(("prev_prime", [n]))
    rows += [("primes_into", [n]) for n in (0, 1, 10, 1000)]
    rows += [("nth_prime", [n]) for n in (0, 1, 2, 10, 100, 1000, 10000, 100000)]
    return rows


def rows_arithmetic() -> list[tuple[str, list]]:
    """Rows of the arithmetic module (n = 0 is refused)."""
    rows: list[tuple[str, list]] = []
    big = [1 << 63, ((1 << 31) - 1) ** 2, (1 << 61) - 1, ((1 << 61) - 1) * 7,
           614889782588491410, U64 - 58, U64, 10**18, 999999999999999989, 3 ** 40,
           2**20 * 3**10 * 5**5 * 7**3, 4294967297, 18446744030759878681]
    ns = [*range(101), *big]
    for name in ("totient", "mobius", "divisor_count", "omega", "big_omega"):
        rows += [(name, [n]) for n in ns]
    for k in (0, 1, 2, 3, 10):
        rows += [("divisor_sigma", [k, n]) for n in [*range(31), *big]]
    return rows


def rows_transforms() -> list[tuple[str, list]]:
    """Rows of the transform and euler_transform modules."""
    seqs = [[], [1], [1] * 10, [2**i for i in range(10)], [(-1) ** i for i in range(12)],
            lcg(1, 20, -1000, 1000), fib_list(25), [1] * 128, [1] * 129,
            [(1 << 120) * (-1) ** i for i in range(8)], lcg(7, 30, -(10**30), 10**30),
            [1 << 126] * 3]
    rows: list[tuple[str, list]] = []
    for name in ("binomial_transform", "inverse_binomial_transform", "mobius_transform",
                 "inverse_mobius_transform"):
        rows += [(name, [s, len(s)]) for s in seqs]
        rows.append((name, [[1, 2, 3], 2]))
    eseqs = [[], [1], [1] * 30, [1] * 120, [2] * 40, [-1] * 30, [1, 0, 0, 0, 0, 0, 0, 0],
             lcg(3, 25, -5, 5), [0, 1] * 15]
    for s in eseqs:
        rows.append(("euler_transform", [s, len(s), len(s)]))
    rows.append(("euler_transform", [[1, 1], 1, 2]))
    rows.append(("euler_transform", [[1, 1], 2, 1]))
    bseqs = [[], [1], f.partitions_into_o(31)[0][1:], fib_list(30)[1:], [1] * 30,
             [2**i for i in range(30)], lcg(5, 25, -100, 100), [10**30] * 3]
    for s in bseqs:
        rows.append(("inverse_euler_transform", [s, len(s), len(s)]))
    rows.append(("inverse_euler_transform", [[1, 1], 1, 2]))
    rows.append(("inverse_euler_transform", [[1, 1], 2, 1]))
    return rows


def rows_recurrences() -> list[tuple[str, list]]:
    """Rows of berlekamp_massey, the linear recurrence terms and the guess."""
    rows: list[tuple[str, list]] = []
    p7 = 10**9 + 7
    bm = [([], p7), ([5], p7), ([0] * 6, p7), ([v % p7 for v in fib_list(12)], p7),
          ([1, 2, 4, 8, 16, 32], 37), ([v % 2 for v in fib_list(20)], 2),
          (lcg(11, 20, 0, p7 - 1), p7), (lcg(12, 30, 0, 96), 97),
          ([1, 1, 2, 3, 5, 8, 13, 21], U64 - 58), ([v % ((1 << 61) - 1) for v in
                                                    fib_list(40)], (1 << 61) - 1)]
    for seq, p in bm:
        length, _ = f.bm_mod(seq, p)
        if 2 * length <= len(seq):
            rows.append(("berlekamp_massey", [seq, p, len(seq), 2 * len(seq) + 2]))
    rows.append(("berlekamp_massey", [[1, 2, 3], 4, 3, 8]))
    rows.append(("berlekamp_massey", [[1, 2, 99], 97, 3, 8]))
    rows.append(("berlekamp_massey", [[1, 2, 3, 4], 97, 3, 10]))
    rows.append(("berlekamp_massey", [[1, 2, 3, 4], 97, 4, 9]))
    lin = [([1, 1], [0, 1], n) for n in (0, 1, 2, 10, 100, 183, 184, 185)]
    lin += [([0, 1], [1, -1], 10**6), ([2, -1], [0, 1], 10**6), ([1, 1, 1], [0, 0, 1], 100),
            ([3, -2], [2, 3], 125), ([3, -2], [2, 3], 126), ([-1], [5], 7),
            ([2, 0, -1], [1, -1, 1], 50), ([2, -1], [1 << 126, (1 << 126) + 1], 5)]
    for coeffs, init, n in lin:
        rows.append(("linear_recurrence_nth", [coeffs, init, n, len(coeffs)]))
    rows.append(("linear_recurrence_nth", [[], [], 3, 0]))
    rows.append(("linear_recurrence_nth", [[1, 1], [0], 3, 2]))
    rows.append(("linear_recurrence_nth", [[1, 1], [0, 1], 3, 1]))
    p61 = (1 << 61) - 1
    mod = [([1, 1], [0, 1], 10, p7), ([1, 1], [0, 1], 10**18, p7), ([1, 1], [0, 1], U64, U64 - 58),
           ([1, 1, 1], [0, 0, 1], 10**15, p61), ([2], [1], 10**18, U64), ([5], [3], 0, 7),
           ([0, 0, 1], [1, 2, 3], 10**12 + 1, 1000), (lcg(4, 8, 0, 96), lcg(5, 8, 0, 96), 10**9,
                                                      97), ([1, 1], [0, 1], 5, 2)]
    for coeffs, init, n, p in mod:
        rows.append(("linear_recurrence_nth_mod", [coeffs, init, n, p, 4 * len(coeffs)]))
    rows.append(("linear_recurrence_nth_mod", [[1, 1], [0, 1], 3, 1, 8]))
    rows.append(("linear_recurrence_nth_mod", [[1, 7], [0, 1], 3, 7, 8]))
    rows.append(("linear_recurrence_nth_mod", [[1, 1], [0, 1, 2], 3, 7, 8]))
    rows.append(("linear_recurrence_nth_mod", [[1, 1], [0, 1], 3, 7, 7]))
    guesses = [fib_list(20), [3**i for i in range(15)], [i**3 for i in range(16)],
               [0] * 6, [5], [1, 2, 3] * 5, f.PRIMES[:20], [1, 1, 2, 6, 24, 120, 720, 5040,
                                                           40320, 362880],
               [2 ** (10 - i) for i in range(11)], [(1 << 126) + i for i in range(10)],
               fib_list(185), [2**i + 1 for i in range(127)], [(-2) ** i for i in range(20)],
               [1, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0], []]
    rows += [("guess_linear_recurrence", [s, len(s), 5 * len(s) + 2]) for s in guesses]
    rows.append(("guess_linear_recurrence", [[1, 2, 3, 4], 3, 22]))
    rows.append(("guess_linear_recurrence", [[1, 2, 3, 4], 4, 21]))
    return rows


def dense_grid(values: list[int], density: int) -> list[int]:
    """Split the widest integer gaps, retaining all original points up to saturation."""
    points = set(values)
    ordered = sorted(points)
    gaps = [(a - b, a, b) for a, b in itertools.pairwise(ordered) if b - a > 1]
    heapq.heapify(gaps)
    target = len(points) * density
    while gaps and len(points) < target:
        _, a, b = heapq.heappop(gaps)
        mid = (a + b) // 2
        points.add(mid)
        for lo, hi in ((a, mid), (mid, b)):
            if hi - lo > 1:
                heapq.heappush(gaps, (lo - hi, lo, hi))
    return sorted(points)


def dense_sample(name: str, sample: int) -> list:
    """Return a deterministic sequence sample with matching buffer sizes."""
    length = 2 + sample % 29
    seq = lcg(sample + 1, length, -5, 5)
    constant = [sample + 1] * length
    # Constant nonzero sequences have order one and pass the original BM admission
    # check, 2*order <= length. Their integer recurrence is also exact.
    samples = {
        "binomial_transform": [seq, length],
        "inverse_binomial_transform": [seq, length],
        "mobius_transform": [seq, length],
        "inverse_mobius_transform": [seq, length],
        "euler_transform": [seq, length, length],
        "inverse_euler_transform": [seq, length, length],
        "berlekamp_massey": [constant, 10**9 + 7, length, 2 * length + 2],
        "guess_linear_recurrence": [constant, length, 5 * length + 2],
        "linear_recurrence_nth": [[1, 1], [0, 1], sample, 2],
        "linear_recurrence_nth_mod": [[1, 1], [0, 1], sample, 10**9 + 7, 8],
    }
    return samples[name]


def dense_candidates(name: str, base: list[list], density: int) -> Iterator[list]:
    """Supply integer grids or deterministic sequence samples for one fixture family."""
    count = len(base) * density
    if all(len(args) == 1 and isinstance(args[0], int) for args in base):
        return ([n] for n in dense_grid([args[0] for args in base], density))
    if name in {"binomial", "stirling1", "stirling2"}:
        # Fill the triangular integer grid before the isolated large boundary cases.
        # Staying below 200 avoids the oracle's restricted large-n closed forms.
        small = ([n, k] for n in range(201) for k in range(n + 2))
        # Continue sampling the large-n edge for densities beyond the small grid.
        edge = ([n, k] for n in range(201, 201 + count) for k in range(3))
        return itertools.chain(small, edge)
    if name in {"polygonal", "pyramidal", "polygonal_index"}:
        ss = dense_grid(sorted({args[0] for args in base}), density)
        ns = dense_grid(sorted({args[1] for args in base}), density)
        return ([sides, n] for n in ns for sides in ss)
    if name == "divisor_sigma":
        # Dense small integers exercise factorization without sampling hard u64 factors.
        return ([k, n] for n in range(count + 1) for k in (0, 1, 2, 3, 10))
    return (dense_sample(name, sample) for sample in range(count * 2))


def densify(rows: list[tuple[str, list]], density: int) -> list[tuple[str, list]]:
    """Keep the original rows, adding unique inputs to each family's target count."""
    if density == 1:
        return rows
    families: dict[str, list[list]] = {}
    for name, args in rows:
        families.setdefault(name, []).append(args)
    out = rows.copy()
    for name, base in families.items():
        seen = {repr(args) for args in base}
        target = len(base) * density
        for args in dense_candidates(name, base, density):
            if len(seen) >= target:
                break
            key = repr(args)
            if key not in seen:
                seen.add(key)
                out.append((name, args))
    return out


def output_folder(parser: argparse.ArgumentParser, density: int,
                  out: pathlib.Path | None) -> pathlib.Path:
    """Reject invalid density and any alternate output overlapping the shipped fixtures."""
    if density < 1:
        parser.error("--density must be a positive integer")
    if density > 1 and out is None:
        parser.error("--out is required when --density > 1")
    if out is None:
        return FIX
    resolved = out.resolve()
    fixture = FIX.resolve()
    if resolved == fixture or fixture in resolved.parents or resolved in fixture.parents:
        parser.error("--out must be separate from tests/fixtures/")
    for filename in ("values.tsv", "MANIFEST"):
        target = (resolved / filename).resolve()
        if target == fixture or fixture in target.parents:
            parser.error("--out contains a file linked into tests/fixtures/")
    return resolved


def fmt(v: object) -> str:
    """Format an argument or output: int, bool, None (none) or a list of ints."""
    if v is None:
        return "none"
    if isinstance(v, bool):
        return "true" if v else "false"
    if isinstance(v, list):
        return "[" + ",".join(str(int(e)) for e in v) + "]"
    return str(int(v))  # type: ignore[call-overload]


def evaluate(name: str, args: list) -> tuple[str, str, str]:
    """Return the error token, the o field and the x field of one row."""
    o_fn, s_fn, x_fn = FUNCTIONS[name]
    results = []
    for fn in (o_fn, s_fn):
        try:
            results.append(("-", fn(*args)))
        except f.RefusalError as r:
            results.append((str(r), None))
    tokens = {results[0][0], results[1][0]}
    if tokens == {"Overflow", "-"} and name in RULE_OVERFLOW:
        RULE_ROWS.append(f"{name}{args}"[:120])
        results[0] = ("Overflow", None)
    elif results[0] != results[1]:
        sys.exit(f"routes O and S differ: {name}{args}: {results[0]} / {results[1]}")
    error, out = results[0]
    if error != "-":
        return error, "-", "-"
    x = "-"
    if x_fn is not None:
        try:
            xv = x_fn(*args)
        except LookupError:
            xv = None
        if xv is not None:
            if xv != out:
                sys.exit(f"route X differs: {name}{args}: {xv} / {out}")
            x = ";".join(fmt(v) for v in xv)
    return "-", ";".join(fmt(v) for v in out), x


def sha256(path: pathlib.Path) -> str:
    """Return the sha256 of a file."""
    return hashlib.sha256(path.read_bytes()).hexdigest()


def fixture_text(rows: list[tuple[str, list]], date: str, density: int) -> str:
    """Serialize exact rows with metadata for the explicitly requested density."""
    head = [
        (f"# generator: tools/oracle/gen_fixtures.py version {VERSION}, date {date}, "
         f"python {platform.python_version()}, sympy {sympy.__version__}"),
        ("# Exact integers. o = route O (the definition, exact Python integers), checked equal "
         "to route S (a second exact route); x = route X (sympy) where it has the function, "
         "else -."),
        ("# args and outputs are separated by ';'; a list is [a,b,...]; none is Option::None; "
         "a buffer argument is its length."),
        ("# error: - (a value), Overflow (the value or a stated intermediate does not fit the "
         "output type of the crate; for the generic u64/u128 functions: does not fit u128), "
         "NoValue, InvalidInput:<name>."),
        ("# The u64 replay of a generic function expects Overflow when an integer of o is "
         "above u64::MAX (tests/common/mod.rs)."),
        "function\targs\terror\to\tx",
    ]
    if density > 1:
        head.insert(1, f"# density: {density}")
    body = []
    for name, args in rows:
        error, o, x = evaluate(name, args)
        body.append(f"{name}\t{';'.join(fmt(a) for a in args)}\t{error}\t{o}\t{x}")
    return "\n".join(head + body) + "\n"


def main() -> None:
    """Write the fixture file and the MANIFEST."""
    parser = argparse.ArgumentParser()
    parser.add_argument("--date", required=True)
    parser.add_argument("--density", type=int, default=1)
    parser.add_argument("--out", type=pathlib.Path)
    options = parser.parse_args()
    destination = output_folder(parser, options.density, options.out)
    rows = (rows_seed() + rows_combinatorial() + rows_elementary() + rows_partitions()
            + rows_primes() + rows_arithmetic() + rows_transforms() + rows_recurrences())
    rows = densify(rows, options.density)
    text = fixture_text(rows, options.date, options.density)
    destination.mkdir(parents=True, exist_ok=True)
    values = destination / "values.tsv"
    values.write_text(text, encoding="utf-8")
    sources = ["tests/fixtures/values.tsv", "tools/oracle/formulas.py",
               "tools/oracle/gen_fixtures.py"]
    manifest = ["# sha256  data-rows  path (tools/check_fixtures.py checks this file)"]
    for rel in sources:
        n = len(rows) if rel.endswith(".tsv") else 0
        path = values if rel.endswith(".tsv") else ROOT / rel
        # Alternate manifests identify the actual output, not the shipped fixture.
        label = str(values) if rel.endswith(".tsv") and destination != FIX else rel
        manifest.append(f"{sha256(path)}  {n}  {label}")
    (destination / "MANIFEST").write_text("\n".join(manifest) + "\n", encoding="utf-8")
    counts: dict[str, int] = {}
    for name, _ in rows:
        counts[name] = counts.get(name, 0) + 1
    print(f"wrote {len(rows)} rows of {len(counts)} functions")
    for r in RULE_ROWS:
        print(f"  rule overflow (an intermediate value does not fit i128): {r}")
    for name, c in counts.items():
        print(f"  {name} {c}")


if __name__ == "__main__":
    main()
