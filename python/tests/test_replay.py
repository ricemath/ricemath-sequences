# Copyright (c) 2026 Kevin J. Rice
"""Replay native fixture records through the Python package with exact ABI bits."""


def test_fixture_rows_replay() -> None:
    """Given native records, calling Python preserves status, result bits and field."""
    records, _ = read_records()
    differences = [difference for record in records if (difference := compare_call(record))]
    _expect(not differences, "\n".join(differences[:10]))


def test_every_function_covered() -> None:
    """Given the stream, every function has an adapter and END counts every record."""
    records, count = read_records()
    _expect(len(records) == count, "END count differs from R count")
    _expect({record.name for record in records} == set(FUNCTIONS), "function coverage differs")
