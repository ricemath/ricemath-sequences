"""Oracle formulas of ricemath-sequences: exact integers (routes O and S), sympy (route X).

Every function takes the arguments of a fixture row (Python ints and lists of ints) and returns
the outputs of the row as a list (an int, a list of ints or None for "none"), or raises Refuse
with the error token of the row (`Overflow`, `NoValue`, `InvalidInput:<name>`).

Route O is the definition (a recurrence, a sum, a sieve). Route S is a second exact route that
does not share the method of route O. Route X is sympy where sympy has the function (its source
was not read). The overflow rules of the crate (checked arithmetic in a stated order) are mirrored
exactly here: a value that the crate computes in i128 or u128 is checked against the bounds of
that type at every step that the rule names.
"""

from __future__ import annotations

import math
from fractions import Fraction
from typing import NoReturn

import sympy
from sympy.discrete.recurrences import linrec
from sympy.functions.combinatorial.numbers import stirling

U64 = (1 << 64) - 1
U128 = (1 << 128) - 1
I128_MIN = -(1 << 127)
I128_MAX = (1 << 127) - 1
STIRLING_N_MAX = 65535
TRANSFORM_LEN_MAX = 128
P1 = (1 << 61) - 1
P2 = (1 << 31) - 1


class RefusalError(Exception):
    """The row is an error row; the argument is the error token."""


def overflow() -> RefusalError:
    """Return the Overflow refusal."""
    kind = "Overflow"
    return RefusalError(kind)


def invalid(name: str) -> NoReturn:
    """Raise the InvalidInput refusal for the argument name."""
    raise RefusalError("InvalidInput:" + name)


def no_value() -> NoReturn:
    """Raise the NoValue refusal."""
    kind = "NoValue"
    raise RefusalError(kind)


def u128(v: int) -> int:
    """Return v, or raise Overflow when it is outside u128."""
    if v < 0 or v > U128:
        raise overflow()
    return v


def i128(v: int) -> int:
    """Return v, or raise Overflow when it is outside i128 (a checked i128 step)."""
    if v < I128_MIN or v > I128_MAX:
        raise overflow()
    return v


# ---------------------------------------------------------------- the seed module


def fib_o(n: int) -> int:
    """Return F(n) by the recurrence."""
    a, b = 0, 1
    for _ in range(n):
        a, b = b, a + b
        if a > U128:
            raise overflow()
    return a


def fib_doubling(n: int) -> tuple[int, int]:
    """Return (F(n), F(n+1)) by fast doubling (route S)."""
    if n == 0:
        return 0, 1
    a, b = fib_doubling(n >> 1)
    c = a * (2 * b - a)
    d = a * a + b * b
    return (d, c + d) if n & 1 else (c, d)


def fibonacci_o(n: int) -> list:
    """Route O of fibonacci."""
    if n > 1000:
        raise overflow()
    return [u128(fib_o(n))]


def fibonacci_s(n: int) -> list:
    """Route S of fibonacci."""
    if n > 1000:
        raise overflow()
    return [u128(fib_doubling(n)[0])]


def lucas_o(n: int) -> list:
    """Route O of lucas."""
    if n > 1000:
        raise overflow()
    a, b = 2, 1
    for _ in range(n):
        a, b = b, a + b
    return [u128(a)]


def lucas_s(n: int) -> list:
    """Route S of lucas: L(n) = F(n - 1) + F(n + 1), L(0) = 2."""
    if n > 1000:
        raise overflow()
    if n == 0:
        return [2]
    f0, f1 = fib_doubling(n - 1)
    return [u128(f0 + f0 + f1)]


def fibonacci_into_o(length: int) -> list:
    """Route O of fibonacci_into."""
    return [[u128(fib_o(i)) for i in range(length)]]


def fibonacci_into_s(length: int) -> list:
    """Route S of fibonacci_into."""
    return [[u128(fib_doubling(i)[0]) for i in range(length)]]


def fibonacci_index_o(x: int) -> list:
    """Route O of fibonacci_index: search the terms."""
    a, b, n = 0, 1, 0
    while a <= x:
        if a == x:
            return [n]
        a, b, n = b, a + b, n + 1
    return [None]


def fibonacci_index_s(x: int) -> list:
    """Route S: 5 x^2 + 4 or 5 x^2 - 4 is a square, then the index from log."""
    if x == 0:
        return [0]
    ok = any(math.isqrt(5 * x * x + e) ** 2 == 5 * x * x + e for e in (4, -4))
    if not ok:
        return [None]
    n = 1
    while fib_doubling(n)[0] < x:
        n += 1
    return [n]


# ---------------------------------------------------------------- combinatorial


def binomial_o(n: int, k: int) -> list:
    """Route O of binomial."""
    return [u128(math.comb(n, k))]


def binomial_s(n: int, k: int) -> list:
    """Route S: the product of (n - k + i) / i over the smaller k."""
    if k > n:
        return [0]
    k = min(k, n - k)
    num = Fraction(1)
    for i in range(1, k + 1):
        num = num * (n - k + i) / i
    return [u128(int(num))]


def catalan_o(n: int) -> list:
    """Route O of catalan."""
    if n > 1000:
        raise overflow()
    return [u128(math.comb(2 * n, n) // (n + 1))]


def catalan_s(n: int) -> list:
    """Route S: C(n + 1) = sum C(i) C(n - i)."""
    if n > 1000:
        raise overflow()
    c = [1]
    for m in range(n):
        c.append(sum(c[i] * c[m - i] for i in range(m + 1)))
    return [u128(c[n])]


def stirling2_table(n: int) -> list[list[int]]:
    """Return S2(m, j) for m, j <= n by the recurrence."""
    t = [[0] * (n + 2) for _ in range(n + 1)]
    t[0][0] = 1
    for m in range(1, n + 1):
        for j in range(1, m + 1):
            t[m][j] = j * t[m - 1][j] + t[m - 1][j - 1]
    return t


def stirling_near_diagonal(n: int, k: int, kind: int) -> int:
    """Return S2(n, k) or c(n, k) for k >= n - 2 by the closed forms (n large)."""
    d = n - k
    if d == 0:
        return 1
    if d == 1:
        return math.comb(n, 2)
    if d == 2 and kind == 2:
        return math.comb(n, 3) + 3 * math.comb(n, 4)
    if d == 2:
        return (3 * n - 1) * math.comb(n, 3) // 4
    msg = f"no closed form for d = {d}"
    raise ValueError(msg)


def bell_o(n: int) -> list:
    """Route O of bell: the sum of S2(n, k)."""
    if n > 1000:
        raise overflow()
    return [u128(sum(stirling2_table(n)[n]))]


def bell_s(n: int) -> list:
    """Route S of bell: the Bell triangle."""
    if n > 1000:
        raise overflow()
    row = [1]
    for _ in range(n):
        new = [row[-1]]
        for v in row:
            new.append(new[-1] + v)
        row = new
    return [u128(row[0])]


def stirling2_o(n: int, k: int) -> list:
    """Route O of stirling2: the explicit sum over j."""
    if n > STIRLING_N_MAX:
        invalid("n")
    if k > n:
        return [0]
    if k == 0:
        return [1 if n == 0 else 0]
    if k >= 2 and n - k >= 128:  # S2(n, k) >= 2^(n-k+1) - 1: above u128
        raise overflow()
    if k == 1:
        return [1]
    if n > 400:
        return [u128(stirling_near_diagonal(n, k, kind=2))]
    s = sum((-1) ** j * math.comb(k, j) * (k - j) ** n for j in range(k + 1))
    return [u128(s // math.factorial(k))]


def stirling2_s(n: int, k: int) -> list:
    """Route S of stirling2: sympy at small n, the recurrence band otherwise."""
    if n > STIRLING_N_MAX:
        invalid("n")
    if k > n:
        return [0]
    if k >= 2 and n - k >= 128:
        raise overflow()
    if n <= 300:
        return [u128(int(stirling(n, k, kind=2)))]
    # band recurrence over d = m - j
    w = [1 if d == 0 else 0 for d in range(n - k + 1)]
    for j in range(1, k + 1):
        for d in range(n - k + 1):
            w[d] = w[d] + (j * w[d - 1] if d > 0 else 0)
    return [u128(w[n - k])]


def stirling1_o(n: int, k: int) -> list:
    """Route O of stirling1 (unsigned): the recurrence band c(m+1, j) = m c(m, j) + c(m, j-1)."""
    if n > STIRLING_N_MAX:
        invalid("n")
    if k > n:
        return [0]
    if k == 0:
        return [1 if n == 0 else 0]
    if n - k >= 35:  # c(n, k) >= (n - k)!: above u128
        raise overflow()
    w = [1 if d == 0 else 0 for d in range(n - k + 1)]
    for j in range(1, k + 1):
        for d in range(n - k + 1):
            # c(j + d, j) = (j + d - 1) c(j + d - 1, j) + c(j + d - 1, j - 1)
            w[d] = w[d] + ((j + d - 1) * w[d - 1] if d > 0 else 0)
    return [u128(w[n - k])]


def stirling1_s(n: int, k: int) -> list:
    """Route S of stirling1: the coefficient of x^k in x (x + 1) ... (x + n - 1)."""
    if n > STIRLING_N_MAX:
        invalid("n")
    if k > n:
        return [0]
    if k == 0:
        return [1 if n == 0 else 0]
    if n - k >= 35:
        raise overflow()
    if n > 400:
        return [u128(stirling_near_diagonal(n, k, kind=1))]
    poly = [1]
    for m in range(n):
        new = [0] * (len(poly) + 1)
        for i, c in enumerate(poly):
            new[i + 1] += c
            new[i] += m * c
        poly = new
    return [u128(poly[k])]


# ---------------------------------------------------------------- elementary


def factorial_o(n: int) -> list:
    """Route O of factorial."""
    if n > 1000:
        raise overflow()
    return [u128(math.factorial(n))]


def factorial_s(n: int) -> list:
    """Route S of factorial: the product loop."""
    if n > 1000:
        raise overflow()
    p = 1
    for i in range(2, n + 1):
        p *= i
    return [u128(p)]


def double_factorial_o(n: int) -> list:
    """Route O of double_factorial: n (n - 2) (n - 4) ..."""
    if n > 1000:
        raise overflow()
    p = 1
    for i in range(n, 0, -2):
        p *= i
    return [u128(p)]


def double_factorial_s(n: int) -> list:
    """Route S: 2^k k! for n = 2k, (2k)! / (2^k k!) for n = 2k - 1."""
    if n > 1000:
        raise overflow()
    k = (n + 1) // 2
    if n % 2 == 0:
        return [u128(2 ** (n // 2) * math.factorial(n // 2))]
    return [u128(math.factorial(2 * k) // (2**k * math.factorial(k)))]


def subfactorial_o(n: int) -> list:
    """Route O of subfactorial: !n = n !(n - 1) + (-1)^n."""
    if n > 1000:
        raise overflow()
    d = 1
    for m in range(1, n + 1):
        d = m * d + (-1) ** m
    return [u128(d)]


def subfactorial_s(n: int) -> list:
    """Route S: the sum of (-1)^k n! / k!."""
    if n > 1000:
        raise overflow()
    return [u128(sum((-1) ** k * math.factorial(n) // math.factorial(k) for k in range(n + 1)))]


def polygonal_o(s: int, n: int) -> list:
    """Route O of polygonal: ((s - 2) n^2 - (s - 4) n) / 2."""
    if s < 3:
        invalid("s")
    return [u128(((s - 2) * n * n - (s - 4) * n) // 2)]


def polygonal_s(s: int, n: int) -> list:
    """Route S: n + (s - 2) n (n - 1) / 2."""
    if s < 3:
        invalid("s")
    return [u128(n + (s - 2) * math.comb(n, 2))]


def pyramidal_o(s: int, n: int) -> list:
    """Route O of pyramidal: n (n + 1) ((s - 2) n - (s - 5)) / 6."""
    if s < 3:
        invalid("s")
    return [u128(n * (n + 1) * ((s - 2) * n - (s - 5)) // 6)]


def pyramidal_s(s: int, n: int) -> list:
    """Route S: C(n + 1, 2) + (s - 2) C(n + 1, 3), or the sum of polygonal numbers."""
    if s < 3:
        invalid("s")
    if n <= 2000:
        return [u128(sum(polygonal_s(s, i)[0] for i in range(n + 1)))]
    return [u128(math.comb(n + 1, 2) + (s - 2) * math.comb(n + 1, 3))]


def polygonal_index_o(s: int, x: int) -> list:
    """Route O of polygonal_index: the root of the quadratic."""
    if s < 3:
        invalid("s")
    if x == 0:
        return [0]
    disc = (s - 4) ** 2 + 8 * (s - 2) * x
    r = math.isqrt(disc)
    if r * r != disc or (r + s - 4) % (2 * (s - 2)) != 0:
        return [None]
    return [(r + s - 4) // (2 * (s - 2))]


def polygonal_index_s(s: int, x: int) -> list:
    """Route S: bisection on the increasing polygonal numbers."""
    if s < 3:
        invalid("s")
    lo, hi = 0, 1 << 34
    while lo < hi:
        mid = (lo + hi) // 2
        if polygonal_s(s, mid)[0] < x:
            lo = mid + 1
        else:
            hi = mid
    return [lo if polygonal_s(s, lo)[0] == x else None]


# ---------------------------------------------------------------- partitions


def partitions_into_o(length: int) -> list:
    """Route O of partitions_into: the product 1 / (1 - x^k)."""
    p = [1] + [0] * max(length - 1, 0)
    for k in range(1, length):
        for i in range(k, length):
            p[i] += p[i - k]
    return [[u128(v) for v in p[:length]]]


def partitions_into_s(length: int) -> list:
    """Route S: the pentagonal number recurrence."""
    p = [1]
    for n in range(1, length):
        total, k = 0, 1
        while True:
            g1 = k * (3 * k - 1) // 2
            if g1 > n:
                break
            sign = 1 if k % 2 else -1
            total += sign * p[n - g1]
            g2 = k * (3 * k + 1) // 2
            if g2 <= n:
                total += sign * p[n - g2]
            k += 1
        p.append(total)
    return [[u128(v) for v in p[:length]]]


def distinct_partitions_into_o(length: int) -> list:
    """Route O of distinct_partitions_into: the product (1 + x^k)."""
    q = [1] + [0] * max(length - 1, 0)
    for k in range(1, length):
        for i in range(length - 1, k - 1, -1):
            q[i] += q[i - k]
    return [[u128(v) for v in q[:length]]]


def distinct_partitions_into_s(length: int) -> list:
    """Route S: partitions into odd parts (Euler), the product 1 / (1 - x^k), k odd."""
    q = [1] + [0] * max(length - 1, 0)
    for k in range(1, length, 2):
        for i in range(k, length):
            q[i] += q[i - k]
    return [[u128(v) for v in q[:length]]]


# ---------------------------------------------------------------- primes


def is_prime_trial(n: int) -> bool:
    """Return True for a prime n (trial division; for n below 10^12 only)."""
    if n < 2:
        return False
    return all(n % d for d in range(2, math.isqrt(n) + 1))


def is_prime_o(n: int) -> bool:
    """Primality by trial division (small n) or by the factorization of sympy (large n)."""
    if n < 10**10:
        return is_prime_trial(n)
    return sympy.factorint(n) == {n: 1}


def is_prime_s(n: int) -> bool:
    """Primality by a Fermat-and-Lucas check of sympy (sympy.isprime, BPSW)."""
    return bool(sympy.isprime(n))


def next_prime_o(n: int) -> list:
    """Route O of next_prime."""
    m = n + 1
    while not is_prime_s(m):
        m += 1
    if m > U64:
        raise overflow()
    return [m]


def next_prime_s(n: int) -> list:
    """Route S of next_prime (sympy.nextprime)."""
    m = int(sympy.nextprime(n))
    if m > U64:
        raise overflow()
    return [m]


def prev_prime_o(n: int) -> list:
    """Route O of prev_prime."""
    if n <= 2:
        no_value()
    m = n - 1
    while not is_prime_s(m):
        m -= 1
    return [m]


def prev_prime_s(n: int) -> list:
    """Route S of prev_prime (sympy.prevprime)."""
    if n <= 2:
        no_value()
    return [int(sympy.prevprime(n))]


def sieve(limit: int) -> list[int]:
    """Return the primes up to limit (sieve of Eratosthenes)."""
    flags = bytearray([1]) * (limit + 1)
    flags[0:2] = b"\x00\x00"
    for i in range(2, math.isqrt(limit) + 1):
        if flags[i]:
            flags[i * i :: i] = bytearray(len(range(i * i, limit + 1, i)))
    return [i for i, f in enumerate(flags) if f]


PRIMES = sieve(2_000_000)


def primes_into_o(length: int) -> list:
    """Route O of primes_into."""
    return [PRIMES[:length]]


def primes_into_s(length: int) -> list:
    """Route S of primes_into (sympy.prime)."""
    return [[int(sympy.prime(i)) for i in range(1, length + 1)]]


def nth_prime_o(n: int) -> list:
    """Route O of nth_prime."""
    if n == 0:
        invalid("n")
    return [PRIMES[n - 1]]


def nth_prime_s(n: int) -> list:
    """Route S of nth_prime (sympy.prime)."""
    if n == 0:
        invalid("n")
    return [int(sympy.prime(n))]


# ---------------------------------------------------------------- arithmetic


def factorization(n: int) -> dict[int, int]:
    """Return the factorization of n (sympy.factorint; checked by multiplication)."""
    f = {int(p): int(e) for p, e in sympy.factorint(n).items()}
    assert math.prod(p**e for p, e in f.items()) == n
    assert all(is_prime_s(p) for p in f)
    return f


def need_positive(n: int) -> None:
    """Refuse n = 0."""
    if n == 0:
        invalid("n")


def totient_o(n: int) -> list:
    """Route O of totient: the product formula."""
    need_positive(n)
    return [math.prod(p ** (e - 1) * (p - 1) for p, e in factorization(n).items())]


def totient_s(n: int) -> list:
    """Route S of totient: count by gcd for small n, sympy otherwise."""
    need_positive(n)
    if n <= 5000:
        return [sum(1 for k in range(1, n + 1) if math.gcd(k, n) == 1)]
    return [int(sympy.totient(n))]


def mobius_o(n: int) -> list:
    """Route O of mobius."""
    need_positive(n)
    f = factorization(n)
    return [0 if any(e > 1 for e in f.values()) else (-1) ** len(f)]


def mobius_s(n: int) -> list:
    """Route S of mobius: sum over d | n of mu(d) is [n = 1], from the divisors (small n)."""
    need_positive(n)
    if n > 5000:
        return [int(sympy.mobius(n))]
    mu = {1: 1}
    for m in range(2, n + 1):
        mu[m] = -sum(mu[d] for d in range(1, m) if m % d == 0)
    return [mu[n]]


def divisor_count_o(n: int) -> list:
    """Route O of divisor_count."""
    need_positive(n)
    return [math.prod(e + 1 for e in factorization(n).values())]


def divisor_count_s(n: int) -> list:
    """Route S of divisor_count: count divisors (small n), sympy otherwise."""
    need_positive(n)
    if n <= 10**6:
        return [sum(1 for d in range(1, n + 1) if n % d == 0)]
    return [int(sympy.divisor_count(n))]


def divisor_sigma_o(k: int, n: int) -> list:
    """Route O of divisor_sigma: the product of geometric sums."""
    need_positive(n)
    return [u128(math.prod(sum(p ** (k * j) for j in range(e + 1))
                           for p, e in factorization(n).items()))]


def divisor_sigma_s(k: int, n: int) -> list:
    """Route S of divisor_sigma: the sum over the divisors."""
    need_positive(n)
    return [u128(sum(int(d) ** k for d in sympy.divisors(n)))]


def omega_o(n: int) -> list:
    """Route O of omega."""
    need_positive(n)
    return [len(factorization(n))]


def omega_s(n: int) -> list:
    """Route S of omega (sympy.primenu)."""
    need_positive(n)
    return [int(sympy.primenu(n))]


def big_omega_o(n: int) -> list:
    """Route O of big_omega."""
    need_positive(n)
    return [sum(factorization(n).values())]


def big_omega_s(n: int) -> list:
    """Route S of big_omega (sympy.primeomega)."""
    need_positive(n)
    return [int(sympy.primeomega(n))]


# ---------------------------------------------------------------- transforms


def check_out(a: list[int], out_len: int, name: str = "out") -> None:
    """Refuse an output buffer shorter than the input."""
    if out_len < len(a):
        invalid(name)


def binomial_transform_rule(a: list[int], out_len: int, *, sign: bool) -> list:
    """Apply the crate rule: b_n = sum over k ascending of C(n, k) a_k, checked i128 steps."""
    if len(a) > TRANSFORM_LEN_MAX:
        invalid("a")
    check_out(a, out_len)
    out = []
    for n in range(len(a)):
        total = 0
        for k in range(n + 1):
            t = i128(math.comb(n, k) * a[k])
            if sign and (n - k) % 2:
                t = i128(-t)
            total = i128(total + t)
        out.append(total)
    return [out]


def binomial_transform_o(a: list[int], out_len: int) -> list:
    """Route O of binomial_transform."""
    return binomial_transform_rule(a, out_len, sign=False)


def binomial_transform_s(a: list[int], out_len: int) -> list:
    """Route S: the exponential generating function e^x A(x), coefficients exact (no rule)."""
    if len(a) > TRANSFORM_LEN_MAX:
        invalid("a")
    check_out(a, out_len)
    n = len(a)
    ea = [Fraction(v, math.factorial(i)) for i, v in enumerate(a)]
    prod = [sum(ea[k] / math.factorial(m - k) for k in range(m + 1)) for m in range(n)]
    return [[i128(int(c * math.factorial(m))) for m, c in enumerate(prod)]]


def inverse_binomial_transform_o(a: list[int], out_len: int) -> list:
    """Route O of inverse_binomial_transform."""
    return binomial_transform_rule(a, out_len, sign=True)


def inverse_binomial_transform_s(a: list[int], out_len: int) -> list:
    """Route S: the n-th forward difference of the sequence at 0."""
    if len(a) > TRANSFORM_LEN_MAX:
        invalid("a")
    check_out(a, out_len)
    out, row = [], list(a)
    while row:
        out.append(row[0])
        row = [row[i + 1] - row[i] for i in range(len(row) - 1)]
    return [[i128(v) for v in out]]


def mu(n: int) -> int:
    """Return the Moebius function by trial division."""
    m, k, r = n, 2, 1
    while k * k <= m:
        if m % k == 0:
            m //= k
            if m % k == 0:
                return 0
            r = -r
        k += 1
    return -r if m > 1 else r


def mobius_transform_o(a: list[int], out_len: int) -> list:
    """Route O of mobius_transform: b_n = sum over d | n ascending of mu(n / d) a_d (rule)."""
    check_out(a, out_len)
    out = []
    for n in range(1, len(a) + 1):
        total = 0
        for d in range(1, n + 1):
            if n % d == 0 and mu(n // d) != 0:
                total = i128(total + (a[d - 1] if mu(n // d) > 0 else i128(-a[d - 1])))
        out.append(total)
    return [out]


def mobius_transform_s(a: list[int], out_len: int) -> list:
    """Route S: solve sum over d | n of b_d = a_n for b, step by step."""
    check_out(a, out_len)
    b: list[int] = []
    for n in range(1, len(a) + 1):
        b.append(a[n - 1] - sum(b[d - 1] for d in range(1, n) if n % d == 0))
    for v in b:
        i128(v)
    return [b]


def inverse_mobius_transform_o(a: list[int], out_len: int) -> list:
    """Route O of inverse_mobius_transform: b_n = sum over d | n ascending of a_d (rule)."""
    check_out(a, out_len)
    out = []
    for n in range(1, len(a) + 1):
        total = 0
        for d in range(1, n + 1):
            if n % d == 0:
                total = i128(total + a[d - 1])
        out.append(total)
    return [out]


def inverse_mobius_transform_s(a: list[int], out_len: int) -> list:
    """Route S: add a_d to every multiple of d (exact; then the i128 check)."""
    check_out(a, out_len)
    b = [0] * len(a)
    for d in range(1, len(a) + 1):
        for m in range(d, len(a) + 1, d):
            b[m - 1] += a[d - 1]
    for v in b:
        i128(v)
    return [b]


def euler_transform_o(a: list[int], out_len: int, work_len: int) -> list:
    """Route O of euler_transform (the crate rule, checked i128 steps)."""
    check_out(a, out_len)
    if work_len < len(a):
        invalid("work")
    n_max = len(a)
    c = [0] * (n_max + 1)
    for k in range(1, n_max + 1):
        total = 0
        for d in range(1, k + 1):
            if k % d == 0:
                total = i128(total + i128(d * a[d - 1]))
        c[k] = total
    b = [0] * (n_max + 1)
    for n in range(1, n_max + 1):
        total = c[n]
        for k in range(1, n):
            total = i128(total + i128(c[k] * b[n - k]))
        assert total % n == 0
        b[n] = total // n
    return [b[1:]]


def euler_transform_s(a: list[int], out_len: int, work_len: int) -> list:
    """Route S: the power series of the product of (1 - x^k)^(-a_k), exact."""
    check_out(a, out_len)
    if work_len < len(a):
        invalid("work")
    n_max = len(a)
    series = [1] + [0] * n_max
    for k in range(1, n_max + 1):
        ak = a[k - 1]
        # (1 - y)^(-ak) = sum over m of C(ak + m - 1, m) y^m, y = x^k (generalized binomial)
        factor = [0] * (n_max + 1)
        coef = Fraction(1)
        for m in range(n_max // k + 1):
            factor[m * k] = int(coef)
            coef = coef * (ak + m) / (m + 1)
        series = [sum(series[i] * factor[j - i] for i in range(j + 1)) for j in range(n_max + 1)]
    for v in series[1:]:
        i128(v)
    return [series[1:]]


def inverse_euler_transform_o(b: list[int], out_len: int, work_len: int) -> list:
    """Route O of inverse_euler_transform (the crate rule, checked i128 steps)."""
    check_out(b, out_len)
    if work_len < len(b):
        invalid("work")
    n_max = len(b)
    c = [0] * (n_max + 1)
    for n in range(1, n_max + 1):
        total = i128(n * b[n - 1])
        for k in range(1, n):
            total = i128(total - i128(c[k] * b[n - k - 1]))
        c[n] = total
    out = []
    for n in range(1, n_max + 1):
        total = 0
        for d in range(1, n + 1):
            if n % d == 0 and mu(n // d) != 0:
                total = i128(total + (c[d] if mu(n // d) > 0 else i128(-c[d])))
        assert total % n == 0
        out.append(total // n)
    return [out]


def inverse_euler_transform_s(b: list[int], out_len: int, work_len: int) -> list:
    """Route S: find a_n one by one so that the forward series matches b (exact)."""
    check_out(b, out_len)
    if work_len < len(b):
        invalid("work")
    a: list[int] = []
    for n in range(1, len(b) + 1):
        trial = euler_transform_s([*a, 0], n, n)[0]
        a.append(b[n - 1] - trial[n - 1])
    return [a]


# ---------------------------------------------------------------- Berlekamp-Massey


def bm_check(seq: list[int], p: int, out_len: int, work_len: int) -> None:
    """Check the inputs of berlekamp_massey, in the order of the signature."""
    if not is_prime_s(p):
        invalid("p")
    if any(v >= p for v in seq):
        invalid("seq")
    if out_len < len(seq):
        invalid("out")
    if work_len < 2 * len(seq) + 2:
        invalid("work")


def bm_mod(seq: list[int], p: int) -> tuple[int, list[int]]:
    """Massey's algorithm over GF(p); return L and c_1..c_L of a_n = sum c_j a_(n-j)."""
    c, b = [1], [1]
    length, m, bb = 0, 1, 1
    for n, s in enumerate(seq):
        d = s
        for i in range(1, length + 1):
            d = (d + (c[i] if i < len(c) else 0) * seq[n - i]) % p
        if d == 0:
            m += 1
            continue
        coef = d * pow(bb, p - 2, p) % p
        t = list(c)
        need = len(b) + m
        c = c + [0] * max(0, need - len(c))
        for i, v in enumerate(b):
            c[i + m] = (c[i + m] - coef * v) % p
        if 2 * length <= n:
            length, b, bb, m = n + 1 - length, t, d, 1
        else:
            m += 1
    c = c + [0] * (length + 1 - len(c))
    return length, [(-c[i]) % p for i in range(1, length + 1)]


def berlekamp_massey_o(seq: list[int], p: int, out_len: int, work_len: int) -> list:
    """Route O of berlekamp_massey."""
    bm_check(seq, p, out_len, work_len)
    length, coeffs = bm_mod(seq, p)
    return [length, coeffs]


def solve_mod(rows: list[list[int]], rhs: list[int], p: int) -> list[int] | None:
    """Solve rows x = rhs over GF(p) (Gauss); return one solution or None."""
    n = len(rows[0]) if rows else 0
    aug = [[*r, v] for r, v in zip(rows, rhs, strict=True)]
    piv_cols, r = [], 0
    for col in range(n):
        pr = next((i for i in range(r, len(aug)) if aug[i][col] % p), None)
        if pr is None:
            continue
        aug[r], aug[pr] = aug[pr], aug[r]
        inv = pow(aug[r][col], p - 2, p)
        aug[r] = [v * inv % p for v in aug[r]]
        for i in range(len(aug)):
            if i != r and aug[i][col] % p:
                f = aug[i][col]
                aug[i] = [(x - f * y) % p for x, y in zip(aug[i], aug[r], strict=True)]
        piv_cols.append(col)
        r += 1
    if any(all(v % p == 0 for v in row[:-1]) and row[-1] % p for row in aug):
        return None
    x = [0] * n
    for i, col in enumerate(piv_cols):
        x[col] = aug[i][-1]
    return x


def berlekamp_massey_s(seq: list[int], p: int, out_len: int, work_len: int) -> list:
    """Route S: the smallest L whose linear system over GF(p) has a solution (Gauss)."""
    bm_check(seq, p, out_len, work_len)
    for length in range(len(seq) + 1):
        rows = [[seq[i - j] for j in range(1, length + 1)] for i in range(length, len(seq))]
        rhs = [seq[i] for i in range(length, len(seq))]
        if not rows:
            return [length, [0] * length]
        x = solve_mod(rows, rhs, p)
        if x is not None:
            return [length, x]
    raise AssertionError


# ---------------------------------------------------------------- linear recurrences


def linrec_check(coeffs: list[int], init: list[int], work_len: int, need: int) -> None:
    """Check the inputs of linear_recurrence_nth (coeffs, init, work)."""
    if not coeffs:
        invalid("coeffs")
    if len(init) != len(coeffs):
        invalid("init")
    if work_len < need:
        invalid("work")


def linear_recurrence_nth_o(coeffs: list[int], init: list[int], n: int, work_len: int) -> list:
    """Route O of linear_recurrence_nth: the crate rule, checked i128 steps."""
    linrec_check(coeffs, init, work_len, len(coeffs))
    big = len(coeffs)
    if n < big:
        return [init[n]]
    window = list(init)
    for _ in range(big, n + 1):
        total = 0
        for j in range(1, big + 1):
            total = i128(total + i128(coeffs[j - 1] * window[-j]))
        window = [*window[1:], total]
    return [window[-1]]


def companion_power(coeffs: list[int], init: list[int], n: int, p: int | None) -> int:
    """Return a_n through the n-th power of the companion matrix (mod p when p is set)."""
    big = len(coeffs)
    if n < big:
        return init[n] % p if p else init[n]
    m = sympy.zeros(big, big)
    for j in range(big):
        m[0, j] = coeffs[j]
    for i in range(1, big):
        m[i, i - 1] = 1
    state = sympy.Matrix([init[big - 1 - i] for i in range(big)])
    e = n - big + 1
    result = sympy.eye(big)
    base = m
    while e:
        if e & 1:
            result = result * base
            if p:
                result = result.applyfunc(lambda v: v % p)
        base = base * base
        if p:
            base = base.applyfunc(lambda v: v % p)
        e >>= 1
    v = (result * state)[0]
    return int(v % p) if p else int(v)


def linear_recurrence_nth_s(coeffs: list[int], init: list[int], n: int, work_len: int) -> list:
    """Route S: the companion matrix power (exact), then the result check of i128."""
    linrec_check(coeffs, init, work_len, len(coeffs))
    o = linear_recurrence_nth_o(coeffs, init, n, work_len)
    v = companion_power(coeffs, init, n, None)
    assert v == o[0]
    return o


def linear_recurrence_nth_x(coeffs: list[int], init: list[int], n: int, work_len: int) -> list:
    """Route X: sympy linrec."""
    linrec_check(coeffs, init, work_len, len(coeffs))
    if n > 10**4:
        raise LookupError
    return [int(linrec(coeffs, init, n))]


def linrec_mod_check(coeffs: list[int], init: list[int], p: int, work_len: int) -> None:
    """Check the inputs of linear_recurrence_nth_mod: p, coeffs, init, work."""
    if p < 2:
        invalid("p")
    if not coeffs or any(v >= p for v in coeffs):
        invalid("coeffs")
    if len(init) != len(coeffs) or any(v >= p for v in init):
        invalid("init")
    if work_len < 4 * len(coeffs):
        invalid("work")


def linear_recurrence_nth_mod_o(coeffs: list[int], init: list[int], n: int, p: int,
                                work_len: int) -> list:
    """Route O of linear_recurrence_nth_mod: the companion matrix power mod p."""
    linrec_mod_check(coeffs, init, p, work_len)
    return [companion_power(coeffs, init, n, p)]


def linear_recurrence_nth_mod_s(coeffs: list[int], init: list[int], n: int, p: int,
                                work_len: int) -> list:
    """Route S: x^n mod the characteristic polynomial (Fiduccia), mod p, in Python."""
    linrec_mod_check(coeffs, init, p, work_len)
    big = len(coeffs)

    def mulmod(u: list[int], v: list[int]) -> list[int]:
        prod = [0] * (2 * big)
        for i, x in enumerate(u):
            for j, y in enumerate(v):
                prod[i + j] = (prod[i + j] + x * y) % p
        for d in range(2 * big - 1, big - 1, -1):
            t = prod[d]
            if t:
                for j in range(1, big + 1):
                    prod[d - j] = (prod[d - j] + t * coeffs[j - 1]) % p
        return prod[:big]

    res = [1 % p] + [0] * (big - 1)
    base = [0] * big
    if big == 1:
        base[0] = coeffs[0] % p
    else:
        base[1] = 1
    e = n
    while e:
        if e & 1:
            res = mulmod(res, base)
        base = mulmod(base, base)
        e >>= 1
    return [sum(r * v for r, v in zip(res, init, strict=True)) % p]


# ---------------------------------------------------------------- guessing


def bm_rational(seq: list[int]) -> tuple[int, list[Fraction]]:
    """Massey's algorithm over the rationals: L and c_1..c_L."""
    c, b = [Fraction(1)], [Fraction(1)]
    length, m, bb = 0, 1, Fraction(1)
    for n, s in enumerate(seq):
        d = Fraction(s)
        for i in range(1, length + 1):
            d += (c[i] if i < len(c) else 0) * seq[n - i]
        if d == 0:
            m += 1
            continue
        coef = d / bb
        t = list(c)
        c = c + [Fraction(0)] * max(0, len(b) + m - len(c))
        for i, v in enumerate(b):
            c[i + m] -= coef * v
        if 2 * length <= n:
            length, b, bb, m = n + 1 - length, t, d, 1
        else:
            m += 1
    c = c + [Fraction(0)] * (length + 1 - len(c))
    return length, [-c[i] for i in range(1, length + 1)]


def guess_check(seq: list[int], out_len: int, work_len: int) -> None:
    """Check the inputs of guess_linear_recurrence."""
    if out_len < len(seq):
        invalid("out")
    if work_len < 5 * len(seq) + 2:
        invalid("work")


def guess_linear_recurrence_o(seq: list[int], out_len: int, work_len: int) -> list:
    """Route O: the shortest recurrence over the rationals; integer and 2 L <= n, else none."""
    guess_check(seq, out_len, work_len)
    length, coeffs = bm_rational(seq)
    if 2 * length > len(seq) or any(c.denominator != 1 for c in coeffs):
        return [None]
    return [length, [int(c) for c in coeffs]]


def guess_linear_recurrence_mirror(seq: list[int], out_len: int, work_len: int) -> list:
    """Run the method of the crate: Massey mod P1 and P2, CRT lift, exact check in i128."""
    guess_check(seq, out_len, work_len)
    n = len(seq)
    l1, c1 = bm_mod([v % P1 for v in seq], P1)
    if 2 * l1 > n:
        return [None]
    l2, c2 = bm_mod([v % P2 for v in seq], P2)
    if l2 != l1:
        return [None]
    mod = P1 * P2
    inv = pow(P1 % P2, P2 - 2, P2)
    coeffs = []
    for r1, r2 in zip(c1, c2, strict=True):
        x = r1 + P1 * ((r2 - r1) * inv % P2)
        coeffs.append(x - mod if x > mod // 2 else x)
    for i in range(l1, n):
        total = 0
        for j in range(1, l1 + 1):
            total = i128(total + i128(coeffs[j - 1] * seq[i - j]))
        if total != seq[i]:
            return [None]
    return [l1, coeffs]


def guess_linear_recurrence_x(seq: list[int], out_len: int, work_len: int) -> list:
    """Route X: sympy find_linear_recurrence (shortest recurrence of order <= n / 2)."""
    guess_check(seq, out_len, work_len)
    if len(seq) > 20:
        raise LookupError
    k = sympy.Symbol("k")
    found = sympy.sequence(tuple(seq), (k, 0, len(seq) - 1)).find_linear_recurrence(len(seq))
    if not found:
        o = guess_linear_recurrence_o(seq, out_len, work_len)
        return o if o == [None] or o[0] == 0 else [None]
    if any(sympy.Integer(c) != c for c in found) or 2 * len(found) > len(seq):
        return [None]
    return [len(found), [int(c) for c in found]]
