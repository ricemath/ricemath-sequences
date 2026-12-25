"""Reference values for the named numbers and pi(x): python3 -I tools/oracle/gen_named_numbers.py.

Standard library only, exact integers and fractions. It shares no code with the crate and uses
other routes than the crate: the three-term recurrences of the Motzkin and Schroeder numbers, the
Seidel-Entringer triangle for the zigzag numbers, the defining recurrence of the Bernoulli numbers
(sum of binomial(n+1, k) B_k = 0), Genocchi G_n = 2 (1 - 2^n) B_n, a sieve of Eratosthenes for
pi(x) to 10^8 and a dict-based count over the values floor(x/i) for 10^9 and 10^10 (checked here
against the sieve at 10^8). Output: tests/generated/named_numbers.tsv, columns function, n, value
(a fraction is written num/den).
"""

from __future__ import annotations

import pathlib
from fractions import Fraction
from math import comb, isqrt

N = 130
ROOT = pathlib.Path(__file__).resolve().parent.parent.parent
OUT = ROOT / "tests" / "generated" / "named_numbers.tsv"
PI_POINTS = [0, 1, 2, 3, 4, 5, 9, 10, 11, 100, 101, 1000, 9973, 10**4, 10**5, 10**6, 10**7, 10**8]
PI_POINTS += [999_999, 1_000_001]


def motzkin(n: int) -> list[int]:
    """Return M(0..n) from (k + 2) M(k) = (2k + 1) M(k-1) + (3k - 3) M(k-2)."""
    m = [1, 1]
    for k in range(2, n + 1):
        m.append(((2 * k + 1) * m[k - 1] + (3 * k - 3) * m[k - 2]) // (k + 2))
    return m[: n + 1]


def schroeder(n: int) -> list[int]:
    """Return the large Schroeder numbers from (k+1) S(k) = 3 (2k-1) S(k-1) - (k-2) S(k-2)."""
    s = [1, 2]
    for k in range(2, n + 1):
        s.append((3 * (2 * k - 1) * s[k - 1] - (k - 2) * s[k - 2]) // (k + 1))
    return s[: n + 1]


def zigzag(n: int) -> list[int]:
    """Return the zigzag numbers from the Seidel-Entringer triangle."""
    out, row = [1], [1]
    for _ in range(n):
        new = [0]
        for v in reversed(row):
            new.append(new[-1] + v)
        row = new
        out.append(row[-1])
    return out


def bernoulli(n: int) -> list[Fraction]:
    """Return B(0..n) from the recurrence sum of binomial(m+1, k) B(k) = 0."""
    b = [Fraction(1)]
    for m in range(1, n + 1):
        acc = Fraction(0)
        for k in range(m):
            acc += comb(m + 1, k) * b[k]
        b.append(-acc / (m + 1))
    return b


def sieve_counts() -> list[tuple[int, int]]:
    """Return (x, pi(x)) from a sieve of Eratosthenes up to 10^8."""
    limit = 10**8
    sieve = bytearray([1]) * (limit + 1)
    sieve[0:2] = b"\x00\x00"
    for i in range(2, isqrt(limit) + 1):
        if sieve[i]:
            sieve[i * i :: i] = bytearray(len(range(i * i, limit + 1, i)))
    return [(x, sum(sieve[: x + 1])) for x in PI_POINTS]


def count_by_quotients(x: int) -> int:
    """Return pi(x) by sieving a dict over the values floor(x / i)."""
    r = isqrt(x)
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


def pi_rows() -> list[tuple[str, int, str]]:
    """Return the prime_count rows; the quotient count is checked against the sieve."""
    pts = sieve_counts()
    assert count_by_quotients(10**8) == dict(pts)[10**8]
    pts += [(x, count_by_quotients(x)) for x in (10**9, 10**10)]
    return [("prime_count", x, str(c)) for x, c in pts]


def main() -> None:
    """Write the reference file."""
    rows: list[tuple[str, int, str]] = []
    for name, seq in (
        ("motzkin", motzkin(N)),
        ("schroeder_large", schroeder(N)),
        ("zigzag", zigzag(N)),
    ):
        rows += [(name, n, str(v)) for n, v in enumerate(seq)]
    rows += [
        ("schroeder_small", n, str(1 if n == 0 else v // 2)) for n, v in enumerate(schroeder(N))
    ]
    bern = bernoulli(N)
    rows += [("bernoulli", n, f"{v.numerator}/{v.denominator}") for n, v in enumerate(bern)]
    for n, v in enumerate(bern):
        g = 2 * (1 - 2**n) * v
        assert g.denominator == 1
        rows.append(("genocchi", n, str(g.numerator)))
    rows += [("zigzag_work_len", n, str(2 * (n + 1))) for n in range(40)]
    rows += [
        ("prime_count_work_len", x, str(2 * (isqrt(x) + 1)))
        for x in (0, 1, 3, 4, 8, 9, 100, 10**6, 10**10)
    ]
    rows += pi_rows()
    OUT.parent.mkdir(parents=True, exist_ok=True)
    lines = ["# generator: tools/oracle/gen_named_numbers.py", "function\tn\tvalue"]
    lines += [f"{f}\t{n}\t{v}" for f, n, v in rows]
    OUT.write_text("\n".join(lines) + "\n", encoding="utf-8")
    print(f"wrote {len(rows)} rows to {OUT}")


if __name__ == "__main__":
    main()
