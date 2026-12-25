"""Reference values for the named numbers and pi(x): python3 -I tools/oracle/gen_named_numbers.py.

Standard library only, exact integers and fractions. It shares no code with the crate and uses
other routes than the crate: the three-term recurrences of Motzkin and Schroeder numbers, the
Seidel-Entringer triangle for zigzag numbers, the defining recurrence of the Bernoulli numbers
(sum of binomial(n+1, k) B_k = 0), Genocchi G_n = 2 (1 - 2^n) B_n, and a sieve of Eratosthenes
and a hyperbola-free count by trial of the primes for pi(x). Output: tests/generated/named_numbers.tsv
with the columns function, n, value (a fraction as num/den).
"""

from __future__ import annotations

import pathlib
from fractions import Fraction
from math import comb

N = 130
OUT = pathlib.Path(__file__).resolve().parent.parent.parent / "tests" / "generated" / "named_numbers.tsv"


def motzkin(n: int) -> list[int]:
    m = [1, 1]
    for k in range(2, n + 1):
        m.append(((2 * k + 1) * m[k - 1] + (3 * k - 3) * m[k - 2]) // (k + 2))
    return m[: n + 1]


def schroeder(n: int) -> list[int]:
    s = [1, 2]
    for k in range(2, n + 1):
        s.append((3 * (2 * k - 1) * s[k - 1] - (k - 2) * s[k - 2]) // (k + 1))
    return s[: n + 1]


def zigzag(n: int) -> list[int]:
    out, row = [1], [1]
    for m in range(1, n + 1):
        new = [0]
        for v in reversed(row):
            new.append(new[-1] + v)
        row = new
        out.append(row[-1])
    return out


def bernoulli(n: int) -> list[Fraction]:
    b = [Fraction(1)]
    for m in range(1, n + 1):
        b.append(-sum(comb(m + 1, k) * b[k] for k in range(m)) / (m + 1))
    return b


def pi_points() -> list[tuple[int, int]]:
    limit = 10**8
    sieve = bytearray([1]) * (limit + 1)
    sieve[0:2] = b"\x00\x00"
    for i in range(2, int(limit**0.5) + 1):
        if sieve[i]:
            sieve[i * i :: i] = bytearray(len(range(i * i, limit + 1, i)))
    pts = [0, 1, 2, 3, 4, 5, 9, 10, 11, 100, 101, 1000, 9973, 10**4, 10**5, 10**6, 10**7, 10**8, 999_999, 1_000_001]
    return [(x, sum(sieve[: x + 1])) for x in pts] + lucy_points()


def lucy(x: int) -> int:
    r = int(x**0.5)
    while r * r > x:
        r -= 1
    while (r + 1) ** 2 <= x:
        r += 1
    vs = [x // i for i in range(1, r + 1)]
    vs += list(range(vs[-1] - 1, 0, -1))
    s = {v: v - 1 for v in vs}
    for p in range(2, r + 1):
        if s[p] > s[p - 1]:
            for v in vs:
                if v < p * p:
                    break
                s[v] -= s[v // p] - s[p - 1]
    return s[x]


def lucy_points() -> list[tuple[int, int]]:
    return [(10**9, lucy(10**9)), (10**10, lucy(10**10))]


def main() -> None:
    assert lucy(10**8) == sum(1 for _ in [0]) * pi_points()[17][1]
    rows = []
    for name, seq in (("motzkin", motzkin(N)), ("schroeder_large", schroeder(N)), ("zigzag", zigzag(N))):
        rows += [(name, n, str(v)) for n, v in enumerate(seq)]
    rows += [("schroeder_small", n, str(1 if n == 0 else v // 2)) for n, v in enumerate(schroeder(N))]
    bern = bernoulli(N)
    rows += [("bernoulli", n, f"{v.numerator}/{v.denominator}") for n, v in enumerate(bern)]
    for n, v in enumerate(bern):
        g = 2 * (1 - 2**n) * v
        assert g.denominator == 1
        rows.append(("genocchi", n, str(g.numerator)))
    rows += [("zigzag_work_len", n, str(2 * (n + 1))) for n in range(0, 40)]
    rows += [("prime_count_work_len", x, str(2 * (int(x**0.5 + 1e-9) + 1))) for x in (0, 1, 3, 4, 8, 9, 100, 10**6, 10**10)]
    rows += [("prime_count", x, str(c)) for x, c in pi_points()]
    OUT.parent.mkdir(parents=True, exist_ok=True)
    lines = ["# generator: tools/oracle/gen_named_numbers.py", "function\tn\tvalue"]
    lines += [f"{f}\t{n}\t{v}" for f, n, v in rows]
    OUT.write_text("\n".join(lines) + "\n", encoding="utf-8")
    print(f"wrote {len(rows)} rows to {OUT}")


if __name__ == "__main__":
    main()
