# Copyright (c) 2026 Kevin J. Rice
"""Tests of the factor functions; the values are the checks of the Rust test file."""

from __future__ import annotations

import math

import pyrmathsequences as rs
import pytest

_TOLERANCE = 1e-10
_RADICAL_OF_360 = 30
_PROBABLE_PRIME = 2
_LIMIT = 100_000


def _expect(condition: object, message: str = "expectation failed") -> None:
    if not condition:
        pytest.fail(message)


def test_given_u64_max_when_factor_then_seven_primes() -> None:
    """The factors of 2**64 - 1 are seven primes whose product is the input."""
    pairs = rs.factor(2**64 - 1)
    _expect([p for p, _ in pairs] == [3, 5, 17, 257, 641, 65537, 6700417])
    _expect(math.prod(p**e for p, e in pairs) == 2**64 - 1)


def test_given_a_mersenne_prime_when_is_prime_u128_then_probable_prime() -> None:
    """The prime test answers 2, 1 and 0 for a large prime, a small prime and a composite."""
    _expect(rs.is_prime_u128(2**127 - 1) == _PROBABLE_PRIME)
    _expect(rs.is_prime_u128(97) == 1)
    _expect(rs.is_prime_u128(91) == 0)


def test_given_a_u128_when_factor_u128_then_product_is_n() -> None:
    """The cofactor times the found factors is the input."""
    n = 2**100 + 1
    pairs, rest = rs.factor_u128(n, _LIMIT)
    _expect(rest * math.prod(p**e for p, e in pairs) == n)


def test_given_360_when_radical_then_30() -> None:
    """The radical of 360 is 30."""
    _expect(rs.radical(360) == _RADICAL_OF_360)


def test_given_the_abc_triple_when_quality_then_within_1e_10() -> None:
    """The quality of the triple 2, 3**10 * 109, 23**5 is the known value."""
    _expect(abs(rs.abc_quality(2, 3**10 * 109, 23**5) - 1.62991168413) < _TOLERANCE)


def test_given_zero_when_factor_then_invalid_input() -> None:
    """Zero is invalid input for factor and for radical."""
    with pytest.raises(rs.InvalidInputError):
        rs.factor(0)
    with pytest.raises(rs.InvalidInputError):
        rs.radical(0)
