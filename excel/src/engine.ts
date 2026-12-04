import { STATUS, UnitsGlueError } from "../../wasm/js/units-glue.js";
import type { Loaded } from "../../wasm/js/units-glue.js";

export type ExcelErrorCode = "#NUM!" | "#N/A" | "#VALUE!";
type ErrorFactory = (code: ExcelErrorCode, message: string) => unknown;
let current: Loaded | undefined;
let errorFactory: ErrorFactory = (code, message): Error => new Error(`${code}: ${message}`);

export function setEngine(value: Loaded): void {
  current = value;
}

export function engine(): Loaded {
  if (!current) throw new Error("Excel engine is not initialized");
  return current;
}

export function setErrorFactory(factory: ErrorFactory): void {
  errorFactory = factory;
}

export function call<T>(fn: () => T): T {
  try {
    return fn();
  } catch (error: unknown) {
    if (!(error instanceof UnitsGlueError)) throw error;
    const kind = error.status & 255;
    const code = kind === STATUS.INVALID_INPUT || kind === STATUS.NO_VALUE ? "#NUM!" : "#VALUE!";
    throw errorFactory(code, error.message);
  }
}
