import { load } from "../../wasm/js/units-glue.js";
import { setEngine, setErrorFactory } from "./engine.ts";
import * as functions from "./functions.ts";
declare const Office: { onReady(callback: () => Promise<void>): void };
declare const CustomFunctions: {
  associate(id: string, fn: unknown): void;
  Error: new (code: string, message: string) => Error;
  ErrorCode: { invalidNumber: string; notAvailable: string; invalidValue: string };
};
export const registrations = {
  BULK_FIND: functions.bulk_find,
  BULK_SHAPE: functions.bulk_shape,
  PRODUCT: functions.product,
  QUOTIENT: functions.quotient,
  POWER: functions.power,
  ROOT: functions.root,
  FACTOR_VALUE: functions.factor_value,
  CONVERSION: functions.conversion,
  CONVERT: functions.convert,
  CONVERT_EXACT: functions.convert_exact,
  FORMAT_BASE: functions.format_base,
  SYMBOL_OF: functions.symbol_of,
  FIND_UNIT: functions.find_unit,
  FIND_PREFIX: functions.find_prefix,
  PARSE_UNIT: functions.parse_unit,
  CONVERT_TEXT: functions.convert_text,
  CONVERT_TEXT_U: functions.convert_text_u,
  ARGUMENTS: functions.arguments,
  FIND_ARGUMENT: functions.find_argument,
  CHECK_ARGUMENT: functions.check_argument,
};
Office.onReady(async (): Promise<void> => {
  const response = await fetch(new URL("ricemath_units_glue_wasm.wasm", import.meta.url));
  if (!response.ok) throw new Error(`Module fetch failed: ${String(response.status)}`);
  setEngine(await load(await response.arrayBuffer()));
  const codes = {
    "#NUM!": CustomFunctions.ErrorCode.invalidNumber,
    "#N/A": CustomFunctions.ErrorCode.notAvailable,
    "#VALUE!": CustomFunctions.ErrorCode.invalidValue,
  };
  setErrorFactory((code, message): Error => new CustomFunctions.Error(codes[code], message));
  for (const [id, fn] of Object.entries(registrations)) CustomFunctions.associate(id, fn);
});
