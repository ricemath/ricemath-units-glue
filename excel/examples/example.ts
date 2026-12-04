import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { load } from "../../wasm/js/units-glue.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";

export function formatCell(value: number | string): string {
  return typeof value === "number" ? value.toPrecision(12) : value;
}

function print(formula: string, evaluate: () => number | string): void {
  let cell: string;
  try {
    cell = formatCell(evaluate());
  } catch (error: unknown) {
    if (!(error instanceof Error)) throw error;
    cell = error.message;
  }
  console.log(`${formula.padEnd(64)} | ${cell}`);
}

async function main(): Promise<void> {
  const path = process.argv[2];
  if (!path) throw new Error("Usage: example.ts <wasm module>");
  setEngine(await load(readFileSync(path)));
  console.log(`${"Formula".padEnd(64)} | Value / hover message`);
  print('=UNITSGLUE.CONVERT_TEXT(3,"ft","m")', (): number =>
    functions.convert_text(3, "ft", "m"),
  );
  print('=UNITSGLUE.FACTOR_VALUE(UNITSGLUE.POWER("ft",2))', (): number =>
    functions.factor_value(functions.power("ft", 2)),
  );
  print('=UNITSGLUE.SYMBOL_OF("kg*m/s^2")', (): string =>
    functions.symbol_of("kg*m/s^2"),
  );
  print("=UNITSGLUE.FORMAT_BASE({1,1,-2,0,0,0,0},64)", (): string =>
    functions.format_base([[1, 1, -2, 0, 0, 0, 0]], 64),
  );
  print('=UNITSGLUE.CONVERT_TEXT(32,"degF","degC")', (): number =>
    functions.convert_text(32, "degF", "degC"),
  );
  print('=UNITSGLUE.ROOT("m",0)', (): unknown extends never ? never : number => {
    functions.root("m", 0);
    throw new Error("Expected an invalid root");
  });
  print('=UNITSGLUE.CONVERT_TEXT(1,"m","s")', (): number =>
    functions.convert_text(1, "m", "s"),
  );
}

if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  await main();
}
