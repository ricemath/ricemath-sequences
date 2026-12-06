import { SequencesError, STATUS } from "../../wasm/js/sequences.js";
import type { Sequences } from "../../wasm/js/sequences.js";

export type ExcelErrorCode = "#NUM!" | "#N/A" | "#VALUE!";
type ErrorFactory = (code: ExcelErrorCode, message: string) => Error;
let current: Sequences | undefined;
const defaultFactory: ErrorFactory = (code, message) => new Error(`${code}: ${message}`);
let errorFactory = defaultFactory;

export function setEngine(value: Sequences): void {
  current = value;
}

export function engine(): Sequences {
  if (!current) throw new Error("Excel engine is not initialized");
  return current;
}

export function setErrorFactory(factory: ErrorFactory = defaultFactory): void {
  errorFactory = factory;
}

export function call<T>(fn: () => T): T {
  try {
    return fn();
  } catch (error: unknown) {
    if (!(error instanceof SequencesError)) throw error;
    const code =
      error.status === STATUS.INVALID_INPUT || error.status === STATUS.NO_VALUE
        ? "#NUM!"
        : "#VALUE!";
    throw errorFactory(code, `${error.input}: ${error.reason || error.code}`);
  }
}

/** Validate the Excel number before converting it to an exact wrapper integer. */
export function integer(value: number, name: string, max: number, min = 0): number {
  if (!Number.isInteger(value) || value < min || value > max) {
    throw new SequencesError(STATUS.INVALID_INPUT, "invalid_input", name, "integer out of range");
  }
  return value;
}

/** Preserve every result digit when a spreadsheet double cannot carry the integer. */
export function result(value: bigint): number | string {
  return value > 2n ** 53n ? value.toString() : Number(value);
}
