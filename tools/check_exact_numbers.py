# Exact numbers use integer fractions; cited marks data, exact-ok marks limits or constant tables.
"""Check scoped Rust float literals without rounding decimal values."""

from __future__ import annotations

import argparse
import re
from fractions import Fraction
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
# Identifiers are consumed whole so digits inside a name are never numeric tokens.
TOKENS = re.compile(
    r"(?P<base>0[xob][0-9A-Fa-f_]+(?:[ui](?:8|16|32|64|128|size))?)"
    r"|(?P<number>[0-9][0-9_]*(?:\.(?!\.|[^\W\d])[0-9_]*)?"
    r"(?:[eE][+-]?[0-9][0-9_]*)?(?:[fui](?:8|16|32|64|128|size))?)"
    r"|(?P<identifier>[^\W\d]\w*)"
)
HIDDEN = re.compile(
    r'(?P<line>//[^\n]*)|(?P<block>/\*)|(?P<raw>(?:br|cr|r)(?P<hashes>\#*)")'
    r'|(?P<string>(?:b|c)?"(?:\\[\s\S]|[^"\\])*")'
    r"|(?P<char>(?:b)?'(?:\\(?:u\{[0-9a-fA-F_]+\}|x[0-9a-fA-F]{2}|[^\n])|[^'\\\n])')"
    r"|(?P<identifier>[^\W\d]\w*)"
)
MARKS = re.compile(r"^(cited|exact-ok)(-begin)?:\s*(.*)$")


def block_end(text: str, start: int) -> int:
    """Find the end of a Rust block comment, including nested comments."""
    depth = 1
    cursor = start
    for delimiter in re.finditer(r"/\*|\*/", text[start:]):
        depth += 1 if delimiter.group() == "/*" else -1
        cursor = start + delimiter.end()
        if depth == 0:
            return cursor
    return len(text)


def hidden_end(match: re.Match[str], text: str) -> int:
    """Find a token's end, including variable raw-string delimiters."""
    if match.lastgroup == "block":
        return block_end(text, match.end())
    if match.group("raw") is not None:
        terminator = '"' + match.group("hashes")
        end = text.find(terminator, match.end())
        return len(text) if end < 0 else end + len(terminator)
    return match.end()


def mask_noncode(text: str) -> tuple[str, dict[int, str]]:
    """Blank comments and quoted tokens while preserving offsets and newlines."""
    pieces: list[str] = []
    comments: dict[int, str] = {}
    cursor = 0
    line = 1
    while match := HIDDEN.search(text, cursor):
        before = text[cursor : match.start()]
        pieces.append(before)
        line += before.count("\n")
        end = hidden_end(match, text)
        token = text[match.start() : end]
        if match.lastgroup == "line":
            comments[line] = token[2:].strip()
        pieces.append(token if match.lastgroup == "identifier" else re.sub(r"[^\n]", " ", token))
        line += token.count("\n")
        cursor = end
    pieces.append(text[cursor:])
    return "".join(pieces), comments


def marked_lines(comments: dict[int, str], stop: int, path: str) -> tuple[set[int], list[str]]:
    """Resolve line and block marks, and diagnose missing explanations."""
    active: set[str] = set()
    allowed: set[int] = set()
    errors: list[str] = []
    for line in range(1, stop):
        comment = comments.get(line, "")
        if comment in {"cited-end", "exact-ok-end"}:
            active.discard(comment.removesuffix("-end"))
        mark = MARKS.fullmatch(comment)
        if mark:
            if not mark.group(3).strip():
                errors.append(f"{path}:{line}: mark {mark.group(1)} needs text after the colon")
            elif mark.group(2):
                active.add(mark.group(1))
            else:
                allowed.add(line)
        if active:
            allowed.add(line)
    return allowed, errors


def is_decimal(literal: str) -> bool:
    """Distinguish float syntax from plain and suffixed integers."""
    return re.search(r"\.|[eE][+-]?[0-9]|f(?:32|64)$", literal) is not None


def is_exact(literal: str) -> bool:
    """Check the reduced decimal denominator using exact integer arithmetic."""
    value = literal.removesuffix("f32").removesuffix("f64").replace("_", "")
    denominator = Fraction(value).denominator
    return denominator & (denominator - 1) == 0


def line_errors(code: str, path: str, line: int) -> list[str]:
    """Check code tokens on an unmarked line, excluding tuple indices."""
    errors: list[str] = []
    for token in TOKENS.finditer(code):
        if token.lastgroup != "number":
            continue
        start = token.start()
        if start and code[start - 1] == "." and code[max(0, start - 2) : start] != "..":
            continue
        literal = token.group()
        if is_decimal(literal) and not is_exact(literal):
            errors.append(f"{path}:{line}: literal {literal} is not exact; use a fraction or mark")
    return errors


def check_text(text: str, path: str) -> list[str]:
    """Return diagnostics for nonexact decimal literals and empty marks."""
    code, comments = mask_noncode(text)
    lines = code.splitlines()
    stop = next(
        (n for n, line in enumerate(lines, 1) if line.strip() == "#[cfg(test)]"), len(lines) + 1
    )
    allowed, errors = marked_lines(comments, stop, path)
    for number, line in enumerate(lines[: stop - 1], 1):
        if number not in allowed:
            errors.extend(line_errors(line, path, number))
    return errors


def self_test() -> None:
    """Exercise every required Rust form and exact-number mark in memory."""
    passes = (
        "1.0 / 3.0",
        "0.5 + 1.5 + 0.125 + 1e3 + 1e0 + 2.0e1",
        "0.1; // cited: Smith 1990",
        "// cited-begin: Smith 1990\n0.1\n0.2\n// cited-end",
        "1e-18; // exact-ok: stop limit",
        "// exact-ok-begin: formula 4/405\n0.3\n// exact-ok-end",
        "7 + 0xFF + 0b1 + 0o7 + 1_000",
        "pair.0 + pair.1.0; 1..2; 1.max(2); 3u8; 1usize; 2_isize",
        '"0.1"; // 0.1\n/* 0.1 /* 0.2 */ 0.3 */ r#"0.3"#',
        "3f64 + 2_f32 + 1_000.5; 2.; 2.0E1; 125e-3; -0.125",
        "0xff_u8; 0b1_u64; 0o7usize; version2_5e3; value0_1f64",
        "'0'; '\\x30'; '\\u{30}'; b'0'; 0.5",
        'br##"0.1 " still raw"##; c"0.2"; cr#"0.3"#',
        '"escaped \\" 0.1"; "#[cfg(test)]"; 0.5',
        "/* #[cfg(test)] */ 0.5",
        "  // cited-begin: source\n0.1 // comment\n// cited-end\n0.5",
        "#[cfg(test)]\n0.3",
        "fn f<'a>(x: &'a f64) {}",
    )
    failures = (
        "0.3333333333333333",
        "0.1_f64",
        "0.1f32",
        "1e-7",
        "2.5e-3",
        "3.1_41",
        "1_000.1",
        "1.1e0",
        "0.1; // cited:",
        "0.1; // exact-ok:",
        "// cited-begin:",
        "// exact-ok-begin:",
        "// cited:   ",
        "// exact-ok:   ",
        "// exact-ok-begin: formula\n0.1\n// exact-ok-end\n0.2",
        '"// cited: fake"; 0.1',
        "/* // cited: fake */ 0.1",
        '"#[cfg(test)]";\n0.1',
        'r#"#[cfg(test)]"#;\n0.1',
        "/* outer\n/* nested */\n*/\n0.1",
        "'0'; 0.1",
        "fn f<'a>(x: &'a f64) { 0.1; }",
        'r##"0.1"##; 0.2',
        "1..0.1",
        "// cited-begin: source\n0.1\n// cited-end\n0.1",
        "0.1; // note: cited: x",
    )
    for source in passes:
        assert not check_text(source, "memory.rs"), source
    for source in failures:
        assert check_text(source, "memory.rs"), source
    assert check_text("\n0.3333333333333333", "memory.rs") == [
        "memory.rs:2: literal 0.3333333333333333 is not exact; use a fraction or mark"
    ]
    print("check_exact_numbers self-test: ok")


def check_scope(root: Path) -> list[str]:
    """Check every nonempty scope entry and reject missing files."""
    errors: list[str] = []
    for entry in (root / "tools/exact_scope.txt").read_text(encoding="utf-8").splitlines():
        if not entry.strip():
            continue
        path = root / entry
        if not path.is_file():
            errors.append(f"{entry}: not a file")
        else:
            errors.extend(check_text(path.read_text(encoding="utf-8"), entry))
    return errors


def main() -> int:
    """Run either the in-memory self-test or the repository scope check."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--self-test", action="store_true")
    if parser.parse_args().self_test:
        self_test()
        return 0
    try:
        errors = check_scope(ROOT)
    except OSError as error:
        print(f"check_exact_numbers: {error}")
        return 1
    if errors:
        print("\n".join(errors))
        return 1
    print("check_exact_numbers: ok")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
