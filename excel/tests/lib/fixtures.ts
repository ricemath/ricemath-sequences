import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";

export interface Row {
  name: string;
  args: (bigint | bigint[])[];
  bits: bigint[];
  status: number;
  field: string;
}

export function words(text: string): bigint[] {
  return text === "-"
    ? []
    : text.split(",").map((word): bigint => {
        assert.match(word, /^[0-9a-f]{16}$/u);
        return BigInt(`0x${word}`);
      });
}

export function numberBits(value: number): bigint {
  const view = new DataView(new ArrayBuffer(8));
  view.setFloat64(0, value, true);
  return view.getBigUint64(0, true);
}

export function bitsNumber(value: bigint): number {
  const view = new DataView(new ArrayBuffer(8));
  view.setBigUint64(0, value, true);
  return view.getFloat64(0, true);
}

export async function fixtures(): Promise<Row[]> {
  const path = process.env.RICEMATH_SEQUENCES_RESULTS;
  assert.ok(path, "RICEMATH_SEQUENCES_RESULTS must name the native results file");
  const source = (
    await readFile(new URL("../../../tests/fixtures/values.tsv", import.meta.url), "utf8")
  )
    .trimEnd()
    .split("\n")
    .filter((line): boolean => !line.startsWith("#"))
    .slice(1);
  const records = (await readFile(path, "utf8")).trimEnd().split("\n");
  assert.equal(records.pop(), `END ${String(source.length)}`);
  assert.equal(records.length, source.length);
  return records.map((line, index): Row => {
    const [tag, type, , name, id, input, output, status, field, ...extra] = line.split("\t");
    const [fixtureName, args] = (source[index] ?? "").split("\t");
    assert.equal(tag, "R");
    assert.equal(type, "f64");
    assert.equal(extra.length, 0);
    assert.equal(Number(id), index + 1);
    assert.equal(name, fixtureName);
    assert.ok(name && args !== undefined && input && output && status && field);
    words(input); // Validate argument words, including the empty-slot marker.
    return {
      name,
      args: args
        .split(";")
        .map((arg): bigint | bigint[] =>
          arg.startsWith("[")
            ? arg.slice(1, -1).split(",").filter(Boolean).map(BigInt)
            : BigInt(arg),
        ),
      bits: words(output),
      status: Number(status),
      field,
    };
  });
}
