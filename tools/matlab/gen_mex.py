"""Generate MEX dispatch and namespace wrappers from the C header."""

import argparse
import difflib
import pathlib
import re

ROOT = pathlib.Path(__file__).resolve().parents[2]
DEST = ROOT / "matlab/generated"
COPYRIGHT = "Copyright (c) 2026 Kevin J. Rice"
# Exports whose caller supplies a wide work buffer: the gateway has no form for it, and the MATLAB
# page names each one with the reason.
WORK_BUFFER_EXPORTS = frozenset({"prime_count", "factor", "factor_u128"})
# Exports with one scalar input and a caller work buffer. The gateway sizes the work buffer
# with the matching *_work_len export, so the MATLAB caller passes only n.
WORK_SCALAR_EXPORTS = frozenset({"zigzag", "zigzag_u128", "bernoulli", "genocchi"})
BITS = {"uint32_t": 32, "uint64_t": 64, "rm_sequences_u128": 128}


def buffer_binding(
    name: str,
    params: list[list[str]],
) -> tuple[list[tuple[str, str]], list[str]]:
    """Render vector conversion and caller-owned buffers using the C length rules."""
    inputs = [
        (kind, arg)
        for kind, arg in params
        if "const" in kind or ("*" not in kind and not arg.endswith("_len"))
    ]
    prefix = not any("const" in kind for kind, _ in params)
    if prefix:
        inputs = [("size_t", "out_len")]
    recurrence = name.startswith("linear_recurrence_nth")
    size = "1" if recurrence else "out_len" if prefix else f"{inputs[0][1]}_len"
    work = {
        "berlekamp_massey": "2 * seq_len + 2",
        "guess_linear_recurrence": "5 * seq_len + 2",
        "linear_recurrence_nth": "coeffs_len",
        "linear_recurrence_nth_mod": "4 * coeffs_len",
    }.get(name, size)
    code = [f"static mxArray *vector_{name}(const mxArray **values, CallError *error)", "{"]
    allocated = []
    for index, (kind, arg) in enumerate(inputs):
        if "const" in kind:
            base = kind.replace("const ", "").replace(" *", "")
            signed = base == "rm_sequences_i128"
            code.extend(
                [
                    f"    const size_t {arg}_len = vector_length(values[{index}]);",
                    f"    {base} *{arg} = storage({arg}_len, sizeof(*{arg}));",
                    f"    for (size_t i = 0; i < {arg}_len; ++i) {{",
                    (
                        f"        {arg}[i] = ({base}) integer_value(mxGetPr(values[{index}])[i], "
                        f'{128 if signed else 64}, {int(signed)}, "{arg}");'
                    ),
                    "    }",
                ]
            )
            allocated.append(arg)
        else:
            bits = "(int) (sizeof(size_t) * 8)" if kind == "size_t" else BITS[kind]
            code.append(
                f"    const {kind} {arg} = ({kind}) integer_value("
                f'scalar_value(values[{index}]), {bits}, 0, "{arg}");'
            )
    for kind, arg in params:
        if "*" not in kind or "const" in kind:
            continue
        base = kind.replace(" *", "")
        if arg in ("written", "found"):
            code.append(f"    {base} {arg} = 0;")
        else:
            length = work if arg == "work" else size
            code.append(f"    {base} *{arg} = storage({length}, sizeof(*{arg}));")
            allocated.append(arg)
    replacements = {"work_len": work, "out_len": size, "written": "&written", "found": "&found"}
    args = [replacements.get(arg, arg) for _, arg in params]
    code.extend(
        [
            "    RmSequencesErrorDetail detail = {0};",
            f"    const int32_t status = rm_sequences_{name}({', '.join(args)}, &detail);",
            "    error->status = status;",
            "    error->detail = detail;",
        ]
    )
    length = "written" if any(arg == "written" for _, arg in params) else size
    code.extend(
        [
            "    if (status != 0) {",
            *[f"        mxFree({arg});" for arg in allocated],
            "        return mxCreateDoubleMatrix(0, 0, mxREAL);",
            "    }",
            f"    mxArray *result = mxCreateDoubleMatrix((mwSize) ({length}), 1, mxREAL);",
            f"    for (size_t i = 0; i < {length}; ++i) {{",
            "        mxGetPr(result)[i] = (double) out[i];",
            "    }",
        ]
    )
    code.extend(f"    mxFree({arg});" for arg in allocated)
    if name == "guess_linear_recurrence":
        code.append("    result = option_result(result, (double) found);")
    code.extend(["    return result;", "}"])
    return inputs, code


def exact_declarations(name: str, params: list[list[str]]) -> tuple[list[str], list[str]]:
    """Decode typed inputs and allocate the caller-specified exact buffers."""
    code: list[str] = []
    allocated = []
    vector = any(arg.endswith("_len") for _, arg in params)
    for kind, arg in params:
        base = kind.replace("const ", "").replace(" *", "")
        if (
            "*" in kind
            and arg not in ("written", "found")
            and (vector and not (arg == "out" and name.startswith("linear_recurrence_")))
        ):
            code.extend(
                (
                    f"    const size_t {arg}_len = read_length(reader);",
                    f"    {base} *{arg} = storage({arg}_len, sizeof(*{arg}));",
                )
            )
            allocated.append(arg)
            if "const" in kind:
                code.extend(
                    [
                        f"    for (size_t i = 0; i < {arg}_len; ++i) {{",
                        f"        {arg}[i] = {read_exact(base)};",
                        "    }",
                    ]
                )
        elif "*" in kind:
            code.append(f"    {base} {arg} = 0;")
        elif arg.endswith("_len"):
            continue
        else:
            code.append(f"    const {kind} {arg} = {read_exact(kind)};")
    return code, allocated


def exact_binding(name: str, params: list[list[str]]) -> list[str]:
    """Render the lossless slot form used for native cross-language replay."""
    code = [f"static mxArray *exact_{name}(Reader *reader, CallError *error)", "{"]
    declarations, allocated = exact_declarations(name, params)
    code.extend(declarations)
    code.append("    reader_end(reader);")
    args = [f"&{arg}" if "*" in kind and arg not in allocated else arg for kind, arg in params]
    code.extend(
        (
            f"    error->status = rm_sequences_{name}({', '.join(args)}, &error->detail);",
            "    mxArray *result = mxCreateNumericMatrix(0, 1, mxUINT64_CLASS, mxREAL);",
            "    if (error->status == 0) {",
        )
    )
    vector = any(arg == "out_len" for _, arg in params)
    optional = any(arg == "found" for _, arg in params)
    out_kind = next(kind.replace(" *", "") for kind, arg in params if arg == "out")
    width = 2 if "128" in out_kind else 1
    length = (
        "written" if any(arg == "written" for _, arg in params) else "out_len" if vector else "1"
    )
    counted = length == "written"
    size = f"({length}) * {width}" + (" + 1" if optional else "")
    size += " + 1" if counted else ""
    code.extend(
        [
            "        mxDestroyArray(result);",
            (
                f"        result = mxCreateNumericMatrix((mwSize) ({size}), "
                "1, mxUINT64_CLASS, mxREAL);"
            ),
            "        Writer writer = {mxGetData(result), 0};",
        ]
    )
    if optional:
        code.append("        write_number(&writer, (double) found);")
    if counted:
        if optional:
            code.append("        if (found != 0) { write_number(&writer, (double) written); }")
        else:
            code.append("        write_number(&writer, (double) written);")
    if not vector:
        if optional:
            code.append("        if (found != 0) {")
        code.append(f"        {write_exact(out_kind, 'out')}")
        if optional:
            code.extend(["        }", "        mxSetM(result, (mwSize) writer.used);"])
    else:
        code.extend(
            [
                f"        for (size_t i = 0; i < {length}; ++i) {{",
                f"            {write_exact(out_kind, 'out[i]')}",
                "        }",
            ]
        )
    if counted:
        code.append("        mxSetM(result, (mwSize) writer.used);")
    code.append("    }")
    code.extend(f"    mxFree({arg});" for arg in allocated)
    code.extend(["    return result;", "}"])
    return code


def read_exact(kind: str) -> str:
    """Decode an ABI slot without floating conversion of wide integers."""
    if kind == "rm_sequences_u128":
        return "read_wide(reader)"
    if kind == "rm_sequences_i128":
        return "(rm_sequences_i128) read_wide(reader)"
    if kind == "uint64_t":
        return "read_word(reader)"
    return f'({kind}) checked(read_number(reader), 32, "slot")'


def write_exact(kind: str, value: str) -> str:
    """Encode results in the same slots as the numbered native ABI."""
    if "128" in kind:
        return f"write_wide(&writer, (rm_sequences_u128) {value});"
    if kind == "uint64_t":
        return f"write_word(&writer, {value});"
    return f"write_number(&writer, (double) {value});"


WORK_SCALAR_OUTPUT = {
    "zigzag": "    % Output: double column with one value.\n",
    "zigzag_u128": "    % Output: double column with one value.\n",
    "bernoulli": (
        "    % Output: double column [numerator; denominator], "
        "reduced, denominator positive.\n"
    ),
    "genocchi": "    % Output: double column with one value.\n",
}


def work_scalar_binding(name: str, params: list[list[str]]) -> list[str]:
    """Render the vector and exact forms of an export that takes n and makes its own work."""
    outs = [(kind.replace(" *", ""), arg) for kind, arg in params if "*" in kind and arg == "out"]
    if name == "bernoulli":
        outs = [("rm_sequences_i128", "numerator"), ("rm_sequences_u128", "denominator")]
    pointers = [f"&{arg}" for _, arg in outs]
    width = sum(2 if "128" in kind else 1 for kind, _ in outs)
    count = len(outs)
    decls = [f"    {kind} {arg} = 0;" for kind, arg in outs]
    call = (
        f"rm_sequences_{name}(n, work, work_len, {', '.join(pointers)}, &detail)"
    )
    code = [f"static mxArray *vector_{name}(const mxArray **values, CallError *error)", "{"]
    code.extend(
        [
            '    const uint32_t n = (uint32_t) integer_value(scalar_value(values[0]), 32, 0, "n");',
            "    size_t work_len = 0;",
            "    RmSequencesErrorDetail detail = {0};",
            "    error->status = rm_sequences_zigzag_work_len(n, &work_len, &detail);",
            "    error->detail = detail;",
            "    if (error->status != 0) {",
            "        return mxCreateDoubleMatrix(0, 0, mxREAL);",
            "    }",
            "    rm_sequences_u128 *work = storage(work_len, sizeof(*work));",
        ]
    )
    code.extend(decls)
    code.extend(
        [
            "    detail = (RmSequencesErrorDetail) {0};",
            f"    error->status = {call};",
            "    error->detail = detail;",
            "    mxFree(work);",
            "    if (error->status != 0) {",
            "        return mxCreateDoubleMatrix(0, 0, mxREAL);",
            "    }",
            f"    mxArray *result = mxCreateDoubleMatrix({count}, 1, mxREAL);",
        ]
    )
    for index, (_, arg) in enumerate(outs):
        code.append(f"    mxGetPr(result)[{index}] = (double) {arg};")
    code.extend(["    return result;", "}", ""])
    code.extend((f"static mxArray *exact_{name}(Reader *reader, CallError *error)", "{"))
    code.extend(
        [
            f"    const uint32_t n = {read_exact('uint32_t')};",
            "    reader_end(reader);",
            "    size_t work_len = 0;",
            "    RmSequencesErrorDetail detail = {0};",
            "    error->status = rm_sequences_zigzag_work_len(n, &work_len, &detail);",
            "    error->detail = detail;",
            "    if (error->status != 0) {",
            "        return mxCreateNumericMatrix(0, 1, mxUINT64_CLASS, mxREAL);",
            "    }",
            "    rm_sequences_u128 *work = storage(work_len, sizeof(*work));",
        ]
    )
    code.extend(decls)
    code.extend(
        [
            "    detail = (RmSequencesErrorDetail) {0};",
            f"    error->status = {call};",
            "    error->detail = detail;",
            "    mxFree(work);",
            "    mxArray *result = mxCreateNumericMatrix(0, 1, mxUINT64_CLASS, mxREAL);",
            "    if (error->status == 0) {",
            "        mxDestroyArray(result);",
            f"        result = mxCreateNumericMatrix({width}, 1, mxUINT64_CLASS, mxREAL);",
            "        Writer writer = {mxGetData(result), 0};",
        ]
    )
    for kind, arg in outs:
        code.append(f"        {write_exact(kind, arg)}")
    code.extend(["    }", "    return result;", "}"])
    return code


def generate() -> tuple[dict[str, str], list[str], list[str]]:
    """Render all sequence functions from the header."""
    header = (ROOT / "capi/include/ricemath_sequences.h").read_text()
    files = {"miss_hit.cfg": "enable: false\n"}
    names, skipped, code, entries = [], [], [], []
    pattern = r"/\* ([^\n]+) \*/\nint32_t rm_sequences_(\w+)\(([^;]+)\);"
    for help_text, name, signature in re.findall(pattern, header):
        if "detail" not in signature:
            continue
        if name in WORK_BUFFER_EXPORTS:
            skipped.append(name)
            continue
        params = [part.strip().rsplit(" ", 1) for part in signature.split(",")][:-1]
        if name in WORK_SCALAR_EXPORTS:
            code.extend(work_scalar_binding(name, params))
            entries.append(
                f'    {{"{name}", 1, 0, NULL, vector_{name}, exact_{name}}},'
            )
            names.append(name)
            files[f"+ricemath/+sequences/{name}.m"] = (
                f"function [result, err] = {name}(varargin)\n    % {name.upper()} {help_text}\n"
                f"    % Usage: result = ricemath.sequences.{name}(n);\n"
                "    % Inputs: n, a whole number from 0 up; the work memory is made here.\n"
                f"{WORK_SCALAR_OUTPUT[name]}"
                "    % Double conversion rounds integers beyond flintmax.\n"
                "    % A single struct with uint64 slots uses the exact numbered ABI form.\n"
                "    % Two outputs return an empty result and C error detail on failure.\n"
                "    % Errors: ricemath:sequences:<C kind name>, with C detail text.\n"
                f"    % {COPYRIGHT}\n"
                f"    [result, err] = ricemath_sequences_call(nargout, '{name}', "
                "varargin{:});\nend\n"
            )
            continue
        if any("const" in kind or arg.endswith("_len") for kind, arg in params):
            inputs, body = buffer_binding(name, params)
            code.extend(exact_binding(name, params))
            code.extend(body)
            entries.append(
                f'    {{"{name}", {len(inputs)}, 0, NULL, vector_{name}, exact_{name}}},'
            )
            names.append(name)
            args = ", ".join(arg for _, arg in inputs)
            files[f"+ricemath/+sequences/{name}.m"] = (
                f"function [result, err] = {name}(varargin)\n    % {name.upper()} {help_text}\n"
                f"    % Usage: result = ricemath.sequences.{name}({args});\n"
                "    % Inputs: real integer vectors; prefix functions take a scalar length.\n"
                "    % Output: double column; guess returns a struct with out and found.\n"
                "    % Double conversion rounds integers beyond flintmax.\n"
                "    % A single struct with uint64 slots uses the exact numbered ABI form.\n"
                "    % Two outputs return an empty result and C error detail on failure.\n"
                "    % Errors: ricemath:sequences:<C kind name>, with C detail text.\n"
                f"    % {COPYRIGHT}\n"
                f"    [result, err] = ricemath_sequences_call(nargout, '{name}', "
                "varargin{:});\nend\n"
            )
            continue
        code.extend(exact_binding(name, params))
        inputs = [(kind, arg) for kind, arg in params if "*" not in kind]
        outputs = [(kind.replace(" *", ""), arg) for kind, arg in params if "*" in kind]
        names.append(name)
        code.append(
            f"static int32_t call_{name}(const double *slots, double *z, "
            "RmSequencesErrorDetail *detail)\n{"
        )
        for index, (kind, arg) in enumerate(inputs):
            code.append(
                f'    const {kind} {arg} = ({kind}) checked(slots[{index}], {BITS[kind]}, "{arg}");'
            )
        code.extend(f"    {kind} {arg} = 0;" for kind, arg in outputs)
        args = [arg if "*" not in kind else f"&{arg}" for kind, arg in params]
        code.append(f"    const int32_t status = rm_sequences_{name}({', '.join(args)}, detail);")
        code.extend(f"    z[{index}] = (double) {arg};" for index, (_, arg) in enumerate(outputs))
        code.extend(["    return status;", "}"])
        entries.append(
            f'    {{"{name}", {len(inputs)}, {len(outputs)}, call_{name}, NULL, exact_{name}}},'
        )
        args = ", ".join(arg for _, arg in inputs)
        files[f"+ricemath/+sequences/{name}.m"] = (
            f"function [result, err] = {name}(varargin)\n    % {name.upper()} {help_text}\n"
            f"    % Usage: result = ricemath.sequences.{name}({args});\n"
            f"    % Inputs ({args}): real integer counts/indices, dimensionless; broadcast.\n"
            "    % Output: double array, or struct with C fields out and found.\n"
            "    % Double conversion rounds integers beyond flintmax.\n"
            "    % A single struct with uint64 slots uses the exact numbered ABI form.\n"
            "    % Two outputs return an empty result and C error detail on failure.\n"
            "    % Errors: ricemath:sequences:<C kind name>, with C detail text.\n"
            f"    % {COPYRIGHT}\n"
            f"    [result, err] = ricemath_sequences_call(nargout, '{name}', "
            "varargin{:});\nend\n"
        )
    names.append("version")
    files["+ricemath/+sequences/version.m"] = (
        "function [result, err] = version()\n    % VERSION Return the core crate version string.\n"
        "    % Usage: result = ricemath.sequences.version(); no inputs or units.\n"
        f"    % Output: version text. Errors: MEX loading failures.\n    % {COPYRIGHT}\n"
        "    [result, err] = ricemath_sequences_call(nargout, 'version');\nend\n"
    )
    files["ricemath_sequences_mex_table.h"] = (
        "/* Generated by tools/matlab/gen_mex.py; do not edit. */\n"
        + "\n".join(code)
        + "\nstatic const Binding bindings[] = {\n"
        + "\n".join(entries)
        + "\n};\n"
    )
    return files, names, skipped


def main() -> None:
    """Write outputs, check drift including stale files, or list coverage."""
    parser = argparse.ArgumentParser(description=__doc__)
    group = parser.add_mutually_exclusive_group()
    for flag in ("--check", "--list", "--list-skipped"):
        group.add_argument(flag, action="store_true")
    options = parser.parse_args()
    files, names, skipped = generate()
    if options.list or options.list_skipped:
        selected = skipped if options.list_skipped else names
        if selected:
            print("\n".join(selected))
        return
    existing = {str(path.relative_to(DEST)) for path in DEST.rglob("*") if path.is_file()}
    changed = False
    for name in sorted(existing | files.keys()):
        path = DEST / name
        old = path.read_text() if path.exists() else ""
        new = files.get(name, "")
        if options.check:
            if old != new or name not in files:
                changed = True
                print(
                    "".join(
                        difflib.unified_diff(
                            old.splitlines(keepends=True),
                            new.splitlines(keepends=True),
                            fromfile=str(path),
                            tofile=f"generated/{name}",
                        )
                    )
                )
                if old == new:
                    print(f"Stale file: {path}")
        elif name in files:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(new)
        else:
            path.unlink()
    if changed:
        raise SystemExit(1)


if __name__ == "__main__":
    main()
