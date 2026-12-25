import { OrbitError, STATUS } from "../../wasm/js/orbit.js";
import type { Orbit } from "../../wasm/js/orbit.js";

export type ExcelErrorCode = "#NUM!" | "#N/A" | "#VALUE!";
type ErrorFactory = (code: ExcelErrorCode, message: string) => Error;
let currentEngine: Orbit | undefined;
let errorFactory: ErrorFactory = (code, message): Error => new Error(`${code}: ${message}`);

export function setEngine(value: Orbit): void {
  currentEngine = value;
}

export function engine(): Orbit {
  if (!currentEngine) throw new Error("Orbit engine has not been initialized");
  return currentEngine;
}

export function setErrorFactory(factory: ErrorFactory): void {
  errorFactory = factory;
}

export function call<T>(fn: () => T): T {
  try {
    return fn();
  } catch (error: unknown) {
    if (!(error instanceof OrbitError)) throw error;
    const kind = error.status % 256;
    const code = kind === STATUS.INVALID_INPUT || kind === STATUS.NO_VALUE ? "#NUM!" : "#VALUE!";
    throw errorFactory(code, error.message);
  }
}

/** An error value for one cell of a result. */
export function errorCell(code: ExcelErrorCode, message: string): Error {
  return errorFactory(code, message);
}
