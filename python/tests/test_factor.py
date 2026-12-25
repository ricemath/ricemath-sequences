# Copyright (c) 2026 Kevin J. Rice
"""Tests of the factor functions; the values are the checks of the Rust test file."""

from __future__ import annotations

import math

import pyrmathsequences as rs
import pytest


def test_given_u64_max_when_factor_then_seven_primes() -> None:
    pairs = rs.factor(2**64 - 1)
    assert [p for p, _ in pairs] == [3, 5, 17, 257, 641, 65537, 6700417]
    assert math.prod(p**e for p, e in pairs) == 2**64 - 1


def test_given_a_mersenne_prime_when_is_prime_u128_then_probable_prime() -> None:
    assert rs.is_prime_u128(2**127 - 1) == 2
    assert rs.is_prime_u128(97) == 1
    assert rs.is_prime_u128(91) == 0


def test_given_a_u128_when_factor_u128_then_product_is_n() -> None:
    n = 2**100 + 1
    pairs, rest = rs.factor_u128(n, 100_000)
    assert rest * math.prod(p**e for p, e in pairs) == n


def test_given_360_when_radical_then_30() -> None:
    assert rs.radical(360) == 30


def test_given_the_abc_triple_when_quality_then_within_1e_10() -> None:
    assert abs(rs.abc_quality(2, 3**10 * 109, 23**5) - 1.62991168413) < 1e-10


def test_given_zero_when_factor_then_invalid_input() -> None:
    with pytest.raises(rs.InvalidInputError):
        rs.factor(0)
    with pytest.raises(rs.InvalidInputError):
        rs.radical(0)
