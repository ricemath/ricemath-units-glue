# Travel, fuel and paper sizes: function list

This is a proposal before implementation: 14 travel/fuel functions and one paper
function. Counts are targets, not a reason to add aliases. No public API is added.
The proposed modules are `travel` and `paper`; their creation and exports need a
separate authorized task. Each heading names one base function. The later number
forms are described in the last section.

## Already here

Read against `src/` and `docs/pages/functions.md`:

- `convert`, `convert_exact`, `convert_text`, `converter`, `convert_slice` and
  `conversion` already handle linear conversions of speed, distance, duration,
  area and volume. Do not add wrappers just for km/h to m/s, miles to km, hours to
  minutes, inches to mm, or US gallons to litres.
- `find_unit`, `parse_unit`, `product`, `quotient`, `power`, `root` and
  `factor_value` already build and inspect the units needed here.
- `convert_u`, `convert_text_u`, `convert_ratio`, `convert_text_ratio`, generated
  `_f32` forms, `convert_table`, `convert_table_u`, `call_batch`, `call_batch_f32`,
  `call_batch_stats`, `call_batch_stats_f32`, `merge_statistics` and `status_code`
  already supply measured, exact, table and bulk operations. They do not calculate
  reciprocal fuel economy, trip quantities, pace, or named paper geometry.

## Definitions and numerical contract

All numbers below come from definitions already read in `PLAN.md`,
`tools/oracle/formulas.py` (`INCH`, `_o_table` and `_s_table`), and
`src/generated/units.rs`, or from the task's stated A0 geometry. No outside
publication was read for this proposal; existing SI/NIST citations retain their
recorded read state. Nothing here claims compliance with a paper-size standard.
No table, fitted coefficient, fuel property or vehicle assumption is used.

The local definitions are: inch = 0.0254 m; mile = 12 * 5280 inches =
1.609344 km; US liquid gallon = 231 cubic inches = 3.785411784 L;
km = 1000 m; L = 0.001 m3; hour = 60 minutes. Thus
K = 100 * 3.785411784 / 1.609344 = 112903/480 exactly.
`us` means United States; `km` means kilometre. A gallon in these parts always
means the US liquid gallon. A currency unit (CU) is chosen by the caller; all
prices in one calculation use that same currency, with no exchange rate or tax.

Ranges describe mathematical inputs. For real-valued inputs, finite means finite
in the selected number type. Check inputs in the printed order. Each block's
Errors line includes `InvalidInput` for nonfinite or out-of-range inputs and
`NoValue` for a result outside the number type: overflow or a positive result
that cannot be represented as normal. An exact mathematical zero is valid only
where the result range includes zero. No function silently clamps a value.
Later implementations must avoid unnecessary intermediate overflow and document
rounding for each number form. The examples are mathematical reference values,
not generated crate fixtures. Integers and fractions printed below are exact;
nonintegral decimal outputs have 12 significant digits.

Every worked value was evaluated using Python `fractions.Fraction` (paper roots
with `decimal.Decimal` at precision 60), then checked by the different relation
shown after `check:`. Multiplication back into a balance equation, a separate
trip in base units, or integer fourth-power bounds supplies that second method.

## Part 1: Travel and fuel

### litres_per_100_km_to_miles_per_us_gallon

Inputs: consumption [L/100 km], range (0, infinity).
Result: economy [mile/US gallon], range (0, infinity).
Formula: economy = K / consumption, with K = 112903/480.
Errors: InvalidInput for nonfinite inputs or the stated range violation; NoValue for an unrepresentable result.

- 5 L/100 km -> 47.0429166667 mile/US gallon; check: a 100 km trip gives (100/1.609344) miles / (5/3.785411784) gallons = 112903/2400 mile/US gallon.
- 8 L/100 km -> 29.4018229167 mile/US gallon; check: a 100 km trip gives (100/1.609344) miles / (8/3.785411784) gallons = 112903/3840 mile/US gallon.
- 10 L/100 km -> 23.5214583333 mile/US gallon; check: a 100 km trip gives (100/1.609344) miles / (10/3.785411784) gallons = 112903/4800 mile/US gallon.

Derivation: For a 100 km trip, divide its distance in miles by its fuel in US gallons; this gives 100 * gallon_litres / (mile_km * consumption).

### miles_per_us_gallon_to_litres_per_100_km

Inputs: economy [mile/US gallon], range (0, infinity).
Result: consumption [L/100 km], range (0, infinity).
Formula: consumption = K / economy, with K = 112903/480.
Errors: InvalidInput for nonfinite inputs or the stated range violation; NoValue for an unrepresentable result.

- 20 mile/US gallon -> 11.7607291667 L/100 km; check: one gallon covers 100584/3125 km, so 3.785411784 * 100 / 100584/3125 = 112903/9600 L/100 km.
- 30 mile/US gallon -> 7.84048611111 L/100 km; check: one gallon covers 150876/3125 km, so 3.785411784 * 100 / 150876/3125 = 112903/14400 L/100 km.
- 40 mile/US gallon -> 5.88036458333 L/100 km; check: one gallon covers 201168/3125 km, so 3.785411784 * 100 / 201168/3125 = 112903/19200 L/100 km.

Derivation: One US gallon is 3.785411784 L and covers economy * 1.609344 km; scale that fuel to 100 km.

### litres_per_100_km_to_km_per_litre

Inputs: consumption [L/100 km], range (0, infinity).
Result: economy [km/L], range (0, infinity).
Formula: economy = 100 / consumption.
Errors: InvalidInput for nonfinite inputs or the stated range violation; NoValue for an unrepresentable result.

- 4 L/100 km -> 25 km/L; check: 25 km/L * 4 L = 100 km.
- 5 L/100 km -> 20 km/L; check: 20 km/L * 5 L = 100 km.
- 10 L/100 km -> 10 km/L; check: 10 km/L * 10 L = 100 km.

Derivation: A trip of 100 km uses consumption litres; distance divided by fuel defines economy.

### km_per_litre_to_litres_per_100_km

Inputs: economy [km/L], range (0, infinity).
Result: consumption [L/100 km], range (0, infinity).
Formula: consumption = 100 / economy.
Errors: InvalidInput for nonfinite inputs or the stated range violation; NoValue for an unrepresentable result.

- 10 km/L -> 10 L/100 km; check: 10 L * 10 km/L = 100 km.
- 20 km/L -> 5 L/100 km; check: 5 L * 20 km/L = 100 km.
- 25 km/L -> 4 L/100 km; check: 4 L * 25 km/L = 100 km.

Derivation: The litres needed to cover 100 km equal distance divided by distance per litre.

### trip_fuel

Inputs: distance [km], range [0, infinity); consumption [L/100 km], range [0, infinity).
Result: fuel [L], range [0, infinity).
Formula: fuel = distance * consumption / 100.
Errors: InvalidInput for nonfinite inputs or the stated range violation; NoValue for an unrepresentable result.

- 100 km, 5 L/100 km -> 5 L; check: 5 L / 100 km = 1/20 L/km.
- 250 km, 8 L/100 km -> 20 L; check: 20 L / 250 km = 2/25 L/km.
- 600 km, 6 L/100 km -> 36 L; check: 36 L / 600 km = 3/50 L/km.

Derivation: Constant consumption is fuel per distance; multiply by trip distance. Zero consumption is a permitted caller input, not a vehicle claim.

### trip_fuel_cost

Inputs: distance [km], range [0, infinity); consumption [L/100 km], range [0, infinity); price [CU/L], range [0, infinity).
Result: cost [CU], range [0, infinity).
Formula: cost = distance * consumption * price / 100.
Errors: InvalidInput for nonfinite inputs or the stated range violation; NoValue for an unrepresentable result.

- 100 km, 5 L/100 km, 2 CU/L -> 10 CU; check: 1 lots of 100 km each cost 10 CU.
- 200 km, 8 L/100 km, 1.5 CU/L -> 24 CU; check: 2 lots of 100 km each cost 12 CU.
- 300 km, 6 L/100 km, 1.25 CU/L -> 45/2 CU; check: 3 lots of 100 km each cost 15/2 CU.

Derivation: Trip fuel times the caller price is trip fuel cost; excludes tolls, fixed costs and currency conversion.

### trip_range

Inputs: fuel [L], range [0, infinity); consumption [L/100 km], range (0, infinity).
Result: distance [km], range [0, infinity).
Formula: distance = 100 * fuel / consumption.
Errors: InvalidInput for nonfinite inputs or the stated range violation; NoValue for an unrepresentable result. Zero consumption is invalid even when fuel is zero.

- 40 L, 5 L/100 km -> 800 km; check: 800 km * 5/100 L/km = 40 L.
- 50 L, 8 L/100 km -> 625 km; check: 625 km * 8/100 L/km = 50 L.
- 0 L, 6 L/100 km -> 0 km; check: 0 km * 6/100 L/km = 0 L.

Derivation: Solve fuel = distance * consumption / 100 for distance; no reserve fuel is assumed.

### trip_fuel_consumption

Inputs: fuel [L], range [0, infinity); distance [km], range (0, infinity).
Result: consumption [L/100 km], range [0, infinity).
Formula: consumption = 100 * fuel / distance.
Errors: InvalidInput for nonfinite inputs or the stated range violation; NoValue for an unrepresentable result. Zero distance is invalid even when fuel is zero.

- 20 L, 400 km -> 5 L/100 km; check: 5 * 400/100 L = 20 L.
- 30 L, 500 km -> 6 L/100 km; check: 6 * 500/100 L = 30 L.
- 0 L, 100 km -> 0 L/100 km; check: 0 * 100/100 L = 0 L.

Derivation: Scale measured trip fuel per kilometre to a 100 km distance; uses supplied measurements only.

### fuel_cost_per_km

Inputs: consumption [L/100 km], range [0, infinity); price [CU/L], range [0, infinity).
Result: cost_rate [CU/km], range [0, infinity).
Formula: cost_rate = consumption * price / 100.
Errors: InvalidInput for nonfinite inputs or the stated range violation; NoValue for an unrepresentable result.

- 5 L/100 km, 2 CU/L -> 0.1 CU/km; check: 0.1 CU/km * 100 km = 10 CU, the price of 5 L.
- 8 L/100 km, 1.5 CU/L -> 0.12 CU/km; check: 0.12 CU/km * 100 km = 12 CU, the price of 8 L.
- 0 L/100 km, 3 CU/L -> 0 CU/km; check: 0 CU/km * 100 km = 0 CU, the price of 0 L.

Derivation: Price per litre times litres per kilometre is currency per kilometre; supports trip-budget comparisons.

### travel_speed

Inputs: distance [km], range [0, infinity); duration [h], range (0, infinity).
Result: speed [km/h], range [0, infinity).
Formula: speed = distance / duration.
Errors: InvalidInput for nonfinite inputs or the stated range violation; NoValue for an unrepresentable result. Zero duration is invalid, including 0/0.

- 120 km, 2 h -> 60 km/h; check: 60 km/h * 2 h = 120 km.
- 5 km, 0.5 h -> 10 km/h; check: 10 km/h * 0.5 h = 5 km.
- 0 km, 1 h -> 0 km/h; check: 0 km/h * 1 h = 0 km.

Derivation: Average speed is total distance divided by elapsed duration; no instantaneous motion model is assumed.

### travel_distance

Inputs: speed [km/h], range [0, infinity); duration [h], range [0, infinity).
Result: distance [km], range [0, infinity).
Formula: distance = speed * duration.
Errors: InvalidInput for nonfinite inputs or the stated range violation; NoValue for an unrepresentable result.

- 60 km/h, 2 h -> 120 km; check: 120 km / 2 h = 60 km/h.
- 5 km/h, 0.5 h -> 5/2 km; check: 5/2 km / 0.5 h = 5 km/h.
- 0 km/h, 3 h -> 0 km; check: 0 km / 3 h = 0 km/h.

Derivation: Rearrange the average-speed definition to calculate distance at the supplied average speed.

### travel_time

Inputs: distance [km], range [0, infinity); speed [km/h], range (0, infinity).
Result: duration [h], range [0, infinity).
Formula: duration = distance / speed.
Errors: InvalidInput for nonfinite inputs or the stated range violation; NoValue for an unrepresentable result. Zero speed is invalid even for zero distance.

- 120 km, 60 km/h -> 2 h; check: 2 h * 60 km/h = 120 km.
- 5 km, 10 km/h -> 1/2 h; check: 1/2 h * 10 km/h = 5 km.
- 0 km, 20 km/h -> 0 h; check: 0 h * 20 km/h = 0 km.

Derivation: Solve distance = speed * duration for duration; no stops are added unless reflected in the average speed.

### speed_to_pace

Inputs: speed [km/h], range (0, infinity).
Result: pace [min/km], range (0, infinity).
Formula: pace = 60 / speed.
Errors: InvalidInput for nonfinite inputs or the stated range violation; NoValue for an unrepresentable result. Zero speed has no finite pace.

- 10 km/h -> 6 min/km; check: 6 min/km * 10 km/h = 60 min/h.
- 12 km/h -> 5 min/km; check: 5 min/km * 12 km/h = 60 min/h.
- 15 km/h -> 4 min/km; check: 4 min/km * 15 km/h = 60 min/h.

Derivation: One kilometre takes 1/speed hours; multiply hours by 60 minutes per hour.

### pace_to_speed

Inputs: pace [min/km], range (0, infinity).
Result: speed [km/h], range (0, infinity).
Formula: speed = 60 / pace.
Errors: InvalidInput for nonfinite inputs or the stated range violation; NoValue for an unrepresentable result. Zero pace has no finite speed.

- 4 min/km -> 15 km/h; check: 15 km/h * 4 min/km = 60 min/h.
- 5 min/km -> 12 km/h; check: 12 km/h * 5 min/km = 60 min/h.
- 6 min/km -> 10 km/h; check: 10 km/h * 6 min/km = 60 min/h.

Derivation: At pace minutes per kilometre, distance covered in 60 minutes is 60/pace kilometres.

