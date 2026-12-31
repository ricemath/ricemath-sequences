"""Require Usage, Examples, See also, and Result Errors sections on public functions.

Run with python3 -I tools/lint/check_fn_docs.py. Only the standard library is used.
The check covers explicit unrestricted `pub fn` items (including qualified forms),
not trait declarations or restricted `pub(crate)` helpers. It reads their `///`
blocks, permits intervening attributes, and ignores headings inside fenced examples.
"""

from __future__ import annotations

import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parents[2]
PUBLIC_FN = re.compile(r"\bpub\s+(?:(?:const|async|unsafe|extern)\s+)*fn\s+\w+")
# Mask non-code while retaining offsets and line numbers. Block comments nest in Rust.
NON_CODE = re.compile(
    r'//[^\n]*|/\*|(?:br|cr|r)(?P<hash>\#*)".*?"(?P=hash)'
    r'|"(?:\\.|[^"\\])*"|\'(?:\\.|[^\'\\\n])\'',
    re.DOTALL,
)
DOC_BLOCK = re.compile(
    r"((?:^[ \t]*///(?!/)[^\n]*\n)+)(?:\s*#\[[^\]]*\]\s*)*\s*\Z",
    re.MULTILINE,
)


def mask_non_code(text: str) -> str:
    """Blank comments and literals, preserving all newlines and character offsets."""
    out = []
    position = 0
    while match := NON_CODE.search(text, position):
        out.append(text[position:match.start()])
        end = match.end()
        if match.group() == "/*":
            depth = 1
            while depth and end < len(text):
                marker = re.search(r"/\*|\*/", text[end:])
                if marker is None:
                    end = len(text)
                    break
                depth += 1 if marker.group() == "/*" else -1
                end += marker.end()
        out.append(re.sub(r"[^\n]", " ", text[match.start():end]))
        position = end
    out.append(text[position:])
    return "".join(out)


def sections(doc: str) -> set[str]:
    """Return level-one section headings outside Markdown fenced code blocks."""
    found = set()
    fence = ""
    for line in doc.splitlines():
        content = line.lstrip()[3:].strip()
        marker = re.match(r"(`{3,}|~{3,})", content)
        if marker:
            run = marker.group()
            if not fence:
                fence = run
            elif run.startswith(fence) and not content[len(run):].strip():
                fence = ""
        elif not fence and content.startswith("# "):
            found.add(content[2:].rstrip("#").strip())
    return found


def returns_result(signature: str) -> bool:
    """Check the return type after the balanced argument list, not callback types."""
    depth = 0
    for index in range(signature.find("("), len(signature)):
        char = signature[index]
        if char == "(":
            depth += 1
        elif char == ")":
            depth -= 1
            if depth == 0:
                return re.match(r"\s*->\s*(?:\w+\s*::\s*)*Result\b",
                                signature[index + 1:]) is not None
    return False


def check_source(path: pathlib.Path, text: str) -> list[str]:
    """Return file:line diagnostics for missing sections in one Rust source file."""
    code = mask_non_code(text)
    faults = []
    for item in PUBLIC_FN.finditer(code):
        doc = DOC_BLOCK.search(text[:item.start()])
        found = sections(doc[1]) if doc else set()
        required = ["Usage", "Examples", "See also"]
        signature = re.split(r"[;{]", code[item.start():], maxsplit=1)[0]
        if returns_result(signature):
            required.append("Errors")
        missing = [f"# {heading}" for heading in required if heading not in found]
        if missing:
            line = text.count("\n", 0, item.start()) + 1
            faults.append(f"{path}:{line}: missing {', '.join(missing)}")
    return faults


def main() -> None:
    """Check every src/**/*.rs file and exit 1 when any required section is absent."""
    faults = []
    for path in sorted((ROOT / "src").rglob("*.rs")):
        # The tool writes the documentation of src/generated/ from the plain function.
        if "generated" in path.relative_to(ROOT / "src").parts[:-1]:
            continue
        faults.extend(check_source(path.relative_to(ROOT), path.read_text(encoding="utf-8")))
    for fault in faults:
        print(fault, file=sys.stderr)
    if faults:
        sys.exit(1)
    print("check_fn_docs: all public functions have the required rustdoc sections")


if __name__ == "__main__":
    main()
