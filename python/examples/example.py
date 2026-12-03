#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Print the same checked example as the C library document."""

import sys

import ricemath_sequences as rs

sys.stdout.write(f"fibonacci(10) = {rs.fibonacci(10):.15g}\n")
sys.stdout.write(f"binomial(10, 3) = {rs.binomial(10, 3):.15g}\n")
sys.stdout.write(f"factorial(6) = {rs.factorial(6):.15g}\n")
sys.stdout.write(f"totient(36) = {rs.totient(36):.15g}\n")
sys.stdout.write(f"next_prime(100) = {rs.next_prime(100):.15g}\n")
try:
    rs.totient(0)
except rs.InvalidInputError as error:
    sys.stdout.write(
        f"totient(0): code={error.status} kind={error.kind} name={error.kind_name} "
        f"position={error.position} field={error.name} reason={error.reason}\n",
    )
