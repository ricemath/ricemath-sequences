"""Generate the C declarations from the fixed Rust C boundary forms."""

import re
import sys
from pathlib import Path
from typing import NoReturn

ROOT = Path(__file__).resolve().parent.parent
HEADER = Path("capi/include/ricemath_sequences.h")
TYPES = {
    "u8": "uint8_t", "i8": "int8_t", "u32": "uint32_t", "i32": "int32_t",
    "u64": "uint64_t", "i64": "int64_t", "usize": "size_t", "c_char": "char",
    "f64": "double", "f32": "float", "u128": "rm_sequences_u128",
    "i128": "rm_sequences_i128", "T": "double",
}


def fail(item: str) -> NoReturn:
    """Reject an unsupported or ambiguous source item."""
    raise ValueError(item)


def unique(names: list[str]) -> None:
    """Reject the first repeated name in a declaration namespace."""
    seen = set()
    for name in names:
        if name in seen:
            fail("duplicate name: " + name)
        seen.add(name)


def ctype(rust: str, types: dict[str, str]) -> str:
    """Translate a known Rust scalar or raw pointer type."""
    rust = rust.strip()
    if rust.startswith("*const "):
        return "const " + ctype(rust[7:], types) + " *"
    if rust.startswith("*mut "):
        return ctype(rust[5:], types) + " *"
    if rust not in types:
        fail("unknown type: " + rust)
    return types[rust]


def parameters(text: str, types: dict[str, str]) -> list[str]:
    """Translate named parameters without silently dropping malformed entries."""
    result = []
    for part in text.split(","):
        if not part.strip():
            continue
        match = re.fullmatch(r"\s*(\w+)\s*:\s*(.+?)\s*", part)
        if match is None:
            fail("invalid parameter: " + part)
        name, kind = match.groups()
        result.append(ctype(kind, types) + " " + name)
    unique([param.rsplit(" ", 1)[-1] for param in result])
    return result


def structures(source: str, types: dict[str, str]) -> list[str]:
    """Read every C-layout struct, preserving field order and generic twins."""
    lines = []
    for tail in re.split(r"^#\[repr\(C\)\]", source, flags=re.MULTILINE)[1:]:
        match = re.match(
            r"\s*(?:#\[[^\n]+\]\s*)*pub struct (\w+)(<T>)?\s*\{([^}]+)\}", tail
        )
        if match is None:
            fail("unreadable repr(C) struct: " + tail[:100])
        name, generic, body = match.groups()
        unique([*types, name])
        unique(re.findall(r"pub (\w+):", body))
        for suffix, scalar in (("", "double"), ("_f32", "float")) if generic else (("", "double"),):
            fields = []
            field_types = types | {"T": scalar}
            clean = re.sub(r"///[^\n]*", "", body)
            for field in clean.split(","):
                if not field.strip():
                    continue
                item = re.fullmatch(r"\s*pub (\w+):\s*(.+?)\s*", field)
                if item is None:
                    fail("unreadable struct field: " + name + " " + field)
                field_name, rust = item.groups()
                array = re.fullmatch(r"\[(\w+);\s*(\d+)\]", rust)
                if array:
                    element, length = array.groups()
                    fields.append(ctype(element, field_types) + f" {field_name}[{length}];")
                else:
                    fields.append(ctype(rust, field_types) + " " + field_name + ";")
            twin = name + suffix
            types[twin] = twin
            lines.append(f"typedef struct {twin} {{ {' '.join(fields)} }} {twin};")
    return lines


def abi_kinds(source: str, types: dict[str, str]) -> dict[str, str]:
    """Read every arm of the fixed ABI type macro."""
    macro = re.search(r"macro_rules! abi\s*\{(.*?)\n\}", source, re.DOTALL)
    if macro is None:
        fail("missing abi macro")
    kinds = {}
    for arm in macro[1].split(";"):
        if not arm.strip():
            continue
        match = re.fullmatch(r"\s*\((\w+)\)\s*=>\s*\{\s*(.*?)\s*\}\s*", arm)
        if match is None:
            fail("unreadable abi arm: " + arm)
        kind, rust = match.groups()
        if kind in kinds:
            fail("duplicate abi kind: " + kind)
        kinds[kind] = ctype(rust, types)
    return kinds


def declarations(source: str, types: dict[str, str]) -> list[str]:
    """Read export invocations and fixed C functions strictly."""
    kinds = abi_kinds(source, types)
    lines = []
    names = set()
    exports = re.findall(r"^export!\((.*?)(?=^export!|\Z)", source, re.MULTILINE | re.DOTALL)
    for export in exports:
        match = re.match(r'"([^"\n]*)",\s*(\w+),\s*\(([^)]*)\),', export)
        if match is None:
            fail("export without declaration: " + export[:100])
        doc, name, args = match.groups()
        params = parameters(args, kinds)
        params.append("RmSequencesErrorDetail * detail")
        add_declaration(lines, names, doc, name, ("int32_t", params))
    fixed = re.findall(r'^pub (?:unsafe )?extern "C" fn (.*)', source, re.MULTILINE)
    for function in fixed:
        match = re.fullmatch(r"(\w+)\(([^)]*)\) -> (.+?) \{", function)
        if match is None:
            fail("unreadable fixed function: " + function)
        name, args, result = match.groups()
        prefix = source[:source.index('extern "C" fn ' + name)]
        docs = re.findall(r"^/// (.+)$", prefix, re.MULTILINE)
        if not docs:
            fail("missing function documentation: " + name)
        add_declaration(lines, names, docs[-1], name,
                        (ctype(result, types), parameters(args, types)))
    return lines


def add_declaration(
    lines: list[str], names: set[str], doc: str, name: str, signature: tuple[str, list[str]]
) -> None:
    """Add a uniquely named documented function."""
    if name in names:
        fail("duplicate declaration: " + name)
    names.add(name)
    result, params = signature
    lines.extend(["/* " + doc.replace("*/", "* / ") + " */",
                  f"{result} {name}({', '.join(params) or 'void'});"])


def guard_int128(lines: list[str]) -> list[str]:
    """Wrap each run of declarations that use a 128-bit typedef in one __SIZEOF_INT128__ guard.

    A unit is a comment line with the declaration that follows it, so the comment is guarded too.
    The order of the declarations does not change.
    """
    units: list[list[str]] = []
    for line in lines:
        if line.startswith("/*") or not units or units[-1][-1].endswith(";"):
            units.append([line])
        else:
            units[-1].append(line)
    out: list[str] = []
    guarded = False
    for unit in units:
        wide = any("rm_sequences_u128" in line or "rm_sequences_i128" in line for line in unit)
        if wide and not guarded:
            out.append("#if defined(__SIZEOF_INT128__)")
            guarded = True
        elif not wide and guarded:
            out.append("#endif")
            guarded = False
        out.extend(unit)
    if guarded:
        out.append("#endif")
    return out


def generate(source: str) -> str:
    """Render a complete header from source before the Rust test module."""
    source = source.split("#[cfg(test)]", 1)[0]
    types = TYPES.copy()
    structs = structures(source, types)
    constants = []
    for line in source.splitlines():
        if line.startswith("pub const RM_SEQUENCES_"):
            match = re.fullmatch(r"pub const (RM_SEQUENCES_\w+): (\w+) = (\d+);", line)
            if match is None:
                fail("unreadable constant: " + line)
            name, rust, value = match.groups()
            ctype(rust, types)
            constants.append(f"#define {name} {value}")
    constant_names = [line.split()[1] for line in constants]
    decls = declarations(source, types)
    unique(constant_names + [line.split()[-1][:-1] for line in structs]
           + [line.split("(")[0].split()[-1] for line in decls if line.endswith(";")]
           + ["rm_sequences_i128", "rm_sequences_u128"])
    return "\n".join([
        "/* Generated by python3 -I tools/gen_capi.py. Do not edit by hand. */",
        "#ifndef RICEMATH_SEQUENCES_H", "#define RICEMATH_SEQUENCES_H",
        "#include <stddef.h>", "#include <stdint.h>",
        "#ifdef __cplusplus", 'extern "C" {', "#endif",
        "/* Return code: kind + 256 * (one-based parameter position), or kind alone.",
        " * Kinds: OK=0, INVALID_INPUT=1, OVERFLOW=2, NO_VALUE=3, NULL_POINTER=4,",
        " * PANIC=5, UNKNOWN_ERROR=6. Extract the kind with rm_sequences_error_kind.",
        " * RmSequencesErrorDetail is caller-owned; detail may be NULL. Success zeros it.",
        " * Its set mask marks numeric fields; field and reason are zero-terminated UTF-8.",
        " * Error texts cross only through detail; no error state is stored by the library.",
        " * Non-null pointers must be aligned and valid, even for empty slices; mutable",
        " * buffers, outputs and detail must not overlap each other or input slices.",
        " * Functions with 128-bit parameters or results are declared only when the compiler",
        " * defines __SIZEOF_INT128__ (gcc, clang, clang-cl); otherwise",
        " * RM_SEQUENCES_NO_INT128 is 1. */",
        "#if defined(__SIZEOF_INT128__)",
        "__extension__ typedef unsigned __int128 rm_sequences_u128;",
        "__extension__ typedef __int128 rm_sequences_i128;",
        "#else",
        "#define RM_SEQUENCES_NO_INT128 1",
        "#endif",
        *constants, *structs, *guard_int128(decls),
        "#ifdef __cplusplus", "}", "#endif", "#endif", "",
    ])


def main() -> int:
    """Write the generated header, or compare it without writes in check mode."""
    if sys.argv[1:] not in ([], ["--check"]):
        print("usage: python3 -I tools/gen_capi.py [--check]", file=sys.stderr)
        return 2
    try:
        rendered = generate((ROOT / "capi/src/lib.rs").read_text(encoding="utf-8"))
        target = ROOT / HEADER
        if sys.argv[1:]:
            if not target.exists() or target.read_text(encoding="utf-8") != rendered:
                print("not current: " + HEADER.as_posix(), file=sys.stderr)
                return 1
        else:
            target.parent.mkdir(parents=True, exist_ok=True)
            target.write_text(rendered, encoding="utf-8")
    except (OSError, ValueError) as error:
        print(str(error), file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
