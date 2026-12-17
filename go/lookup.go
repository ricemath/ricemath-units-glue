package unitsglue

import (
	"math"
	"math/big"
	"slices"
	"strings"
	"unicode/utf8"
)

// FindUnit resolves a case-sensitive symbol to its SI mapping, exact symbols first,
// then da, then single-character prefixes. Prefixes multiply the factor by 10^exponent.
// PrefixNotAllowedError at byte 0 rejects forbidden prefixes; UnknownUnitError at
// byte 0 rejects absent or empty symbols; NoValueError rejects exact factor overflow.
func FindUnit(symbol string) (Unit, error) {
	if row := lookupUnitRow(symbol); row != nil {
		return row.Unit, nil
	}
	for _, deca := range []bool{true, false} {
		for _, p := range &lookupPrefixes {
			if (deca && p.Symbol != "da") || (!deca && utf8.RuneCountInString(p.Symbol) != 1) {
				continue
			}
			rest, ok := strings.CutPrefix(symbol, p.Symbol)
			if !ok || rest == "" {
				continue
			}
			row := lookupUnitRow(rest)
			if row == nil {
				continue
			}
			if !row.Prefixable {
				return Unit{}, &PrefixNotAllowedError{Position: 0}
			}
			return prefixedLookupUnit(row, p.Exponent)
		}
	}
	return Unit{}, &UnknownUnitError{Position: 0}
}

func lookupUnitRow(symbol string) *UnitDef {
	if i := slices.IndexFunc(lookupUnits[:], func(row UnitDef) bool { return row.Symbol == symbol }); i >= 0 {
		return &lookupUnits[i]
	}
	return nil
}

func prefixedLookupUnit(row *UnitDef, exponent int32) (Unit, error) {
	ten, err := RationalFromInt(big.NewInt(10))
	if err != nil {
		return Unit{}, err
	}
	scale, err := ten.CheckedPowi(exponent)
	if err != nil {
		return Unit{}, err
	}
	factor, err := row.Unit.Factor().CheckedMul(scale)
	if err != nil {
		return Unit{}, err
	}
	return NewUnit(row.Unit.Dimension(), factor, row.Unit.Pi())
}

// FindPrefix returns the exact SI prefix row, representing a unitless 10^Exponent.
// UnknownUnitError at byte 0 rejects absent symbols, including empty or extra text.
func FindPrefix(symbol string) (*Prefix, error) {
	if i := slices.IndexFunc(lookupPrefixes[:], func(p Prefix) bool { return p.Symbol == symbol }); i >= 0 {
		return &lookupPrefixes[i], nil
	}
	return nil, &UnknownUnitError{Position: 0}
}

// lookupRational constructs trusted generated i128 table constants.
func lookupRational(num, den string) Rational {
	value, ok := new(big.Rat).SetString(num + "/" + den)
	if !ok {
		panic("invalid generated rational")
	}
	r, err := NewRational(value.Num(), value.Denom())
	if err != nil {
		panic(err)
	}
	return r
}

// Mechanically translated from src/generated/units.rs, the output of
// tools/oracle/gen_fixtures.py; table order and stored float bits are preserved.
var lookupUnits = [...]UnitDef{
	{Symbol: "m", Name: "metre", Kind: KindSiBase, Prefixable: true, Unit: unitFromParts(NewDimension(0, 1, 0, 0, 0, 0, 0), lookupRational("1", "1"), 0, lookupRational("0", "1"), math.Float64frombits(0x3ff0_0000_0000_0000))}, //nolint:misspell // public unit name, same as the Rust table
	{Symbol: "kg", Name: "kilogram", Kind: KindSiBase, Prefixable: false, Unit: unitFromParts(NewDimension(1, 0, 0, 0, 0, 0, 0), lookupRational("1", "1"), 0, lookupRational("0", "1"), math.Float64frombits(0x3ff0_0000_0000_0000))},
	{Symbol: "g", Name: "gram", Kind: KindSiBase, Prefixable: true, Unit: unitFromParts(NewDimension(1, 0, 0, 0, 0, 0, 0), lookupRational("1", "1000"), 0, lookupRational("0", "1"), math.Float64frombits(0x3f50_624d_d2f1_a9fc))},
	{Symbol: "s", Name: "second", Kind: KindSiBase, Prefixable: true, Unit: unitFromParts(NewDimension(0, 0, 1, 0, 0, 0, 0), lookupRational("1", "1"), 0, lookupRational("0", "1"), math.Float64frombits(0x3ff0_0000_0000_0000))},
	{Symbol: "A", Name: "ampere", Kind: KindSiBase, Prefixable: true, Unit: unitFromParts(NewDimension(0, 0, 0, 1, 0, 0, 0), lookupRational("1", "1"), 0, lookupRational("0", "1"), math.Float64frombits(0x3ff0_0000_0000_0000))},
	{Symbol: "K", Name: "kelvin", Kind: KindSiBase, Prefixable: true, Unit: unitFromParts(NewDimension(0, 0, 0, 0, 1, 0, 0), lookupRational("1", "1"), 0, lookupRational("0", "1"), math.Float64frombits(0x3ff0_0000_0000_0000))},
	{Symbol: "mol", Name: "mole", Kind: KindSiBase, Prefixable: true, Unit: unitFromParts(NewDimension(0, 0, 0, 0, 0, 1, 0), lookupRational("1", "1"), 0, lookupRational("0", "1"), math.Float64frombits(0x3ff0_0000_0000_0000))},
	{Symbol: "cd", Name: "candela", Kind: KindSiBase, Prefixable: true, Unit: unitFromParts(NewDimension(0, 0, 0, 0, 0, 0, 1), lookupRational("1", "1"), 0, lookupRational("0", "1"), math.Float64frombits(0x3ff0_0000_0000_0000))},
	{Symbol: "rad", Name: "radian", Kind: KindSiDerived, Prefixable: true, Unit: unitFromParts(NewDimension(0, 0, 0, 0, 0, 0, 0), lookupRational("1", "1"), 0, lookupRational("0", "1"), math.Float64frombits(0x3ff0_0000_0000_0000))},
	{Symbol: "sr", Name: "steradian", Kind: KindSiDerived, Prefixable: true, Unit: unitFromParts(NewDimension(0, 0, 0, 0, 0, 0, 0), lookupRational("1", "1"), 0, lookupRational("0", "1"), math.Float64frombits(0x3ff0_0000_0000_0000))},
	{Symbol: "Hz", Name: "hertz", Kind: KindSiDerived, Prefixable: true, Unit: unitFromParts(NewDimension(0, 0, -1, 0, 0, 0, 0), lookupRational("1", "1"), 0, lookupRational("0", "1"), math.Float64frombits(0x3ff0_0000_0000_0000))},
	{Symbol: "N", Name: "newton", Kind: KindSiDerived, Prefixable: true, Unit: unitFromParts(NewDimension(1, 1, -2, 0, 0, 0, 0), lookupRational("1", "1"), 0, lookupRational("0", "1"), math.Float64frombits(0x3ff0_0000_0000_0000))},
	{Symbol: "Pa", Name: "pascal", Kind: KindSiDerived, Prefixable: true, Unit: unitFromParts(NewDimension(1, -1, -2, 0, 0, 0, 0), lookupRational("1", "1"), 0, lookupRational("0", "1"), math.Float64frombits(0x3ff0_0000_0000_0000))},
	{Symbol: "J", Name: "joule", Kind: KindSiDerived, Prefixable: true, Unit: unitFromParts(NewDimension(1, 2, -2, 0, 0, 0, 0), lookupRational("1", "1"), 0, lookupRational("0", "1"), math.Float64frombits(0x3ff0_0000_0000_0000))},
	{Symbol: "W", Name: "watt", Kind: KindSiDerived, Prefixable: true, Unit: unitFromParts(NewDimension(1, 2, -3, 0, 0, 0, 0), lookupRational("1", "1"), 0, lookupRational("0", "1"), math.Float64frombits(0x3ff0_0000_0000_0000))},
	{Symbol: "C", Name: "coulomb", Kind: KindSiDerived, Prefixable: true, Unit: unitFromParts(NewDimension(0, 0, 1, 1, 0, 0, 0), lookupRational("1", "1"), 0, lookupRational("0", "1"), math.Float64frombits(0x3ff0_0000_0000_0000))},
	{Symbol: "V", Name: "volt", Kind: KindSiDerived, Prefixable: true, Unit: unitFromParts(NewDimension(1, 2, -3, -1, 0, 0, 0), lookupRational("1", "1"), 0, lookupRational("0", "1"), math.Float64frombits(0x3ff0_0000_0000_0000))},
	{Symbol: "F", Name: "farad", Kind: KindSiDerived, Prefixable: true, Unit: unitFromParts(NewDimension(-1, -2, 4, 2, 0, 0, 0), lookupRational("1", "1"), 0, lookupRational("0", "1"), math.Float64frombits(0x3ff0_0000_0000_0000))},
	{Symbol: "ohm", Name: "ohm", Kind: KindSiDerived, Prefixable: true, Unit: unitFromParts(NewDimension(1, 2, -3, -2, 0, 0, 0), lookupRational("1", "1"), 0, lookupRational("0", "1"), math.Float64frombits(0x3ff0_0000_0000_0000))},
	{Symbol: "S", Name: "siemens", Kind: KindSiDerived, Prefixable: true, Unit: unitFromParts(NewDimension(-1, -2, 3, 2, 0, 0, 0), lookupRational("1", "1"), 0, lookupRational("0", "1"), math.Float64frombits(0x3ff0_0000_0000_0000))},
	{Symbol: "Wb", Name: "weber", Kind: KindSiDerived, Prefixable: true, Unit: unitFromParts(NewDimension(1, 2, -2, -1, 0, 0, 0), lookupRational("1", "1"), 0, lookupRational("0", "1"), math.Float64frombits(0x3ff0_0000_0000_0000))},
	{Symbol: "T", Name: "tesla", Kind: KindSiDerived, Prefixable: true, Unit: unitFromParts(NewDimension(1, 0, -2, -1, 0, 0, 0), lookupRational("1", "1"), 0, lookupRational("0", "1"), math.Float64frombits(0x3ff0_0000_0000_0000))},
	{Symbol: "H", Name: "henry", Kind: KindSiDerived, Prefixable: true, Unit: unitFromParts(NewDimension(1, 2, -2, -2, 0, 0, 0), lookupRational("1", "1"), 0, lookupRational("0", "1"), math.Float64frombits(0x3ff0_0000_0000_0000))},
	{Symbol: "degC", Name: "degree Celsius", Kind: KindSiDerived, Prefixable: false, Unit: unitFromParts(NewDimension(0, 0, 0, 0, 1, 0, 0), lookupRational("1", "1"), 0, lookupRational("5463", "20"), math.Float64frombits(0x3ff0_0000_0000_0000))},
	{Symbol: "lm", Name: "lumen", Kind: KindSiDerived, Prefixable: true, Unit: unitFromParts(NewDimension(0, 0, 0, 0, 0, 0, 1), lookupRational("1", "1"), 0, lookupRational("0", "1"), math.Float64frombits(0x3ff0_0000_0000_0000))},
	{Symbol: "lx", Name: "lux", Kind: KindSiDerived, Prefixable: true, Unit: unitFromParts(NewDimension(0, -2, 0, 0, 0, 0, 1), lookupRational("1", "1"), 0, lookupRational("0", "1"), math.Float64frombits(0x3ff0_0000_0000_0000))},
	{Symbol: "Bq", Name: "becquerel", Kind: KindSiDerived, Prefixable: true, Unit: unitFromParts(NewDimension(0, 0, -1, 0, 0, 0, 0), lookupRational("1", "1"), 0, lookupRational("0", "1"), math.Float64frombits(0x3ff0_0000_0000_0000))},
	{Symbol: "Gy", Name: "gray", Kind: KindSiDerived, Prefixable: true, Unit: unitFromParts(NewDimension(0, 2, -2, 0, 0, 0, 0), lookupRational("1", "1"), 0, lookupRational("0", "1"), math.Float64frombits(0x3ff0_0000_0000_0000))},
	{Symbol: "Sv", Name: "sievert", Kind: KindSiDerived, Prefixable: true, Unit: unitFromParts(NewDimension(0, 2, -2, 0, 0, 0, 0), lookupRational("1", "1"), 0, lookupRational("0", "1"), math.Float64frombits(0x3ff0_0000_0000_0000))},
	{Symbol: "kat", Name: "katal", Kind: KindSiDerived, Prefixable: true, Unit: unitFromParts(NewDimension(0, 0, -1, 0, 0, 1, 0), lookupRational("1", "1"), 0, lookupRational("0", "1"), math.Float64frombits(0x3ff0_0000_0000_0000))},
	{Symbol: "L", Name: "litre", Kind: KindSiAccepted, Prefixable: true, Unit: unitFromParts(NewDimension(0, 3, 0, 0, 0, 0, 0), lookupRational("1", "1000"), 0, lookupRational("0", "1"), math.Float64frombits(0x3f50_624d_d2f1_a9fc))}, //nolint:misspell // public unit name, same as the Rust table
	{Symbol: "l", Name: "litre", Kind: KindSiAccepted, Prefixable: true, Unit: unitFromParts(NewDimension(0, 3, 0, 0, 0, 0, 0), lookupRational("1", "1000"), 0, lookupRational("0", "1"), math.Float64frombits(0x3f50_624d_d2f1_a9fc))}, //nolint:misspell // public unit name, same as the Rust table
	{Symbol: "bar", Name: "bar", Kind: KindSiAccepted, Prefixable: true, Unit: unitFromParts(NewDimension(1, -1, -2, 0, 0, 0, 0), lookupRational("100000", "1"), 0, lookupRational("0", "1"), math.Float64frombits(0x40f8_6a00_0000_0000))},
	{Symbol: "min", Name: "minute", Kind: KindSiAccepted, Prefixable: false, Unit: unitFromParts(NewDimension(0, 0, 1, 0, 0, 0, 0), lookupRational("60", "1"), 0, lookupRational("0", "1"), math.Float64frombits(0x404e_0000_0000_0000))},
	{Symbol: "h", Name: "hour", Kind: KindSiAccepted, Prefixable: false, Unit: unitFromParts(NewDimension(0, 0, 1, 0, 0, 0, 0), lookupRational("3600", "1"), 0, lookupRational("0", "1"), math.Float64frombits(0x40ac_2000_0000_0000))},
	{Symbol: "d", Name: "day", Kind: KindSiAccepted, Prefixable: false, Unit: unitFromParts(NewDimension(0, 0, 1, 0, 0, 0, 0), lookupRational("86400", "1"), 0, lookupRational("0", "1"), math.Float64frombits(0x40f5_1800_0000_0000))},
	{Symbol: "deg", Name: "degree (angle)", Kind: KindSiAccepted, Prefixable: false, Unit: unitFromParts(NewDimension(0, 0, 0, 0, 0, 0, 0), lookupRational("1", "180"), 1, lookupRational("0", "1"), math.Float64frombits(0x3f91_df46_a252_9d39))},
	{Symbol: "in", Name: "inch", Kind: KindCustomary, Prefixable: false, Unit: unitFromParts(NewDimension(0, 1, 0, 0, 0, 0, 0), lookupRational("127", "5000"), 0, lookupRational("0", "1"), math.Float64frombits(0x3f9a_0275_2546_0aa6))},
	{Symbol: "ft", Name: "foot", Kind: KindCustomary, Prefixable: false, Unit: unitFromParts(NewDimension(0, 1, 0, 0, 0, 0, 0), lookupRational("381", "1250"), 0, lookupRational("0", "1"), math.Float64frombits(0x3fd3_81d7_dbf4_87fd))},
	{Symbol: "mi", Name: "mile (international)", Kind: KindCustomary, Prefixable: false, Unit: unitFromParts(NewDimension(0, 1, 0, 0, 0, 0, 0), lookupRational("201168", "125"), 0, lookupRational("0", "1"), math.Float64frombits(0x4099_2560_4189_374c))},
	{Symbol: "lb", Name: "pound (mass, avoirdupois)", Kind: KindCustomary, Prefixable: false, Unit: unitFromParts(NewDimension(1, 0, 0, 0, 0, 0, 0), lookupRational("45359237", "100000000"), 0, lookupRational("0", "1"), math.Float64frombits(0x3fdd_07a8_4ab7_5e51))},
	{Symbol: "lbm", Name: "pound (mass, avoirdupois)", Kind: KindCustomary, Prefixable: false, Unit: unitFromParts(NewDimension(1, 0, 0, 0, 0, 0, 0), lookupRational("45359237", "100000000"), 0, lookupRational("0", "1"), math.Float64frombits(0x3fdd_07a8_4ab7_5e51))},
	{Symbol: "lbf", Name: "pound-force", Kind: KindCustomary, Prefixable: false, Unit: unitFromParts(NewDimension(1, 1, -2, 0, 0, 0, 0), lookupRational("8896443230521", "2000000000000"), 0, lookupRational("0", "1"), math.Float64frombits(0x4011_cafa_9b6b_9dd7))},
	{Symbol: "psi", Name: "pound-force per square inch", Kind: KindCustomary, Prefixable: false, Unit: unitFromParts(NewDimension(1, -1, -2, 0, 0, 0, 0), lookupRational("8896443230521", "1290320000"), 0, lookupRational("0", "1"), math.Float64frombits(0x40ba_eec1_ddf7_0f99))},
	{Symbol: "atm", Name: "standard atmosphere", Kind: KindCustomary, Prefixable: false, Unit: unitFromParts(NewDimension(1, -1, -2, 0, 0, 0, 0), lookupRational("101325", "1"), 0, lookupRational("0", "1"), math.Float64frombits(0x40f8_bcd0_0000_0000))},
	{Symbol: "torr", Name: "torr", Kind: KindCustomary, Prefixable: false, Unit: unitFromParts(NewDimension(1, -1, -2, 0, 0, 0, 0), lookupRational("20265", "152"), 0, lookupRational("0", "1"), math.Float64frombits(0x4060_aa50_d794_35e5))},
	{Symbol: "Torr", Name: "torr", Kind: KindCustomary, Prefixable: false, Unit: unitFromParts(NewDimension(1, -1, -2, 0, 0, 0, 0), lookupRational("20265", "152"), 0, lookupRational("0", "1"), math.Float64frombits(0x4060_aa50_d794_35e5))},
	{Symbol: "mmHg", Name: "millimetre of mercury (conventional)", Kind: KindCustomary, Prefixable: false, Unit: unitFromParts(NewDimension(1, -1, -2, 0, 0, 0, 0), lookupRational("26664477483", "200000000"), 0, lookupRational("0", "1"), math.Float64frombits(0x4060_aa50_ff69_8225))}, //nolint:misspell // public unit name, same as the Rust table
	{Symbol: "BTU_IT", Name: "British thermal unit (IT)", Kind: KindCustomary, Prefixable: false, Unit: unitFromParts(NewDimension(1, 2, -2, 0, 0, 0, 0), lookupRational("52752792631", "50000000"), 0, lookupRational("0", "1"), math.Float64frombits(0x4090_7c39_316d_e12f))},
	{Symbol: "Btu", Name: "British thermal unit (IT)", Kind: KindCustomary, Prefixable: false, Unit: unitFromParts(NewDimension(1, 2, -2, 0, 0, 0, 0), lookupRational("52752792631", "50000000"), 0, lookupRational("0", "1"), math.Float64frombits(0x4090_7c39_316d_e12f))},
	{Symbol: "cal_IT", Name: "calorie (IT)", Kind: KindCustomary, Prefixable: false, Unit: unitFromParts(NewDimension(1, 2, -2, 0, 0, 0, 0), lookupRational("10467", "2500"), 0, lookupRational("0", "1"), math.Float64frombits(0x4010_bf48_7fcb_923a))},
	{Symbol: "kWh", Name: "kilowatt hour", Kind: KindCustomary, Prefixable: false, Unit: unitFromParts(NewDimension(1, 2, -2, 0, 0, 0, 0), lookupRational("3600000", "1"), 0, lookupRational("0", "1"), math.Float64frombits(0x414b_7740_0000_0000))},
	{Symbol: "hp", Name: "horsepower (mechanical)", Kind: KindCustomary, Prefixable: false, Unit: unitFromParts(NewDimension(1, 2, -3, 0, 0, 0, 0), lookupRational("37284993579113511", "50000000000000"), 0, lookupRational("0", "1"), math.Float64frombits(0x4087_4d99_5645_aa01))},
	{Symbol: "gal", Name: "gallon (US liquid)", Kind: KindCustomary, Prefixable: false, Unit: unitFromParts(NewDimension(0, 3, 0, 0, 0, 0, 0), lookupRational("473176473", "125000000000"), 0, lookupRational("0", "1"), math.Float64frombits(0x3f6f_0295_7a0d_b492))},
	{Symbol: "degR", Name: "degree Rankine", Kind: KindTemperature, Prefixable: false, Unit: unitFromParts(NewDimension(0, 0, 0, 0, 1, 0, 0), lookupRational("5", "9"), 0, lookupRational("0", "1"), math.Float64frombits(0x3fe1_c71c_71c7_1c72))},
	{Symbol: "degF", Name: "degree Fahrenheit", Kind: KindTemperature, Prefixable: false, Unit: unitFromParts(NewDimension(0, 0, 0, 0, 1, 0, 0), lookupRational("5", "9"), 0, lookupRational("45967", "100"), math.Float64frombits(0x3fe1_c71c_71c7_1c72))},
	{Symbol: "delta_degC", Name: "kelvin (a difference in degree Celsius)", Kind: KindTemperature, Prefixable: false, Unit: unitFromParts(NewDimension(0, 0, 0, 0, 1, 0, 0), lookupRational("1", "1"), 0, lookupRational("0", "1"), math.Float64frombits(0x3ff0_0000_0000_0000))},
	{Symbol: "delta_degF", Name: "a difference in degree Fahrenheit", Kind: KindTemperature, Prefixable: false, Unit: unitFromParts(NewDimension(0, 0, 0, 0, 1, 0, 0), lookupRational("5", "9"), 0, lookupRational("0", "1"), math.Float64frombits(0x3fe1_c71c_71c7_1c72))},
}

var lookupPrefixes = [...]Prefix{
	{Symbol: "Q", Name: "quetta", Exponent: 30},
	{Symbol: "R", Name: "ronna", Exponent: 27},
	{Symbol: "Y", Name: "yotta", Exponent: 24},
	{Symbol: "Z", Name: "zetta", Exponent: 21},
	{Symbol: "E", Name: "exa", Exponent: 18},
	{Symbol: "P", Name: "peta", Exponent: 15},
	{Symbol: "T", Name: "tera", Exponent: 12},
	{Symbol: "G", Name: "giga", Exponent: 9},
	{Symbol: "M", Name: "mega", Exponent: 6},
	{Symbol: "k", Name: "kilo", Exponent: 3},
	{Symbol: "h", Name: "hecto", Exponent: 2},
	{Symbol: "da", Name: "deca", Exponent: 1},
	{Symbol: "d", Name: "deci", Exponent: -1},
	{Symbol: "c", Name: "centi", Exponent: -2},
	{Symbol: "m", Name: "milli", Exponent: -3},
	{Symbol: "u", Name: "micro", Exponent: -6},
	{Symbol: "µ", Name: "micro", Exponent: -6},
	{Symbol: "n", Name: "nano", Exponent: -9},
	{Symbol: "p", Name: "pico", Exponent: -12},
	{Symbol: "f", Name: "femto", Exponent: -15},
	{Symbol: "a", Name: "atto", Exponent: -18},
	{Symbol: "z", Name: "zepto", Exponent: -21},
	{Symbol: "y", Name: "yocto", Exponent: -24},
	{Symbol: "r", Name: "ronto", Exponent: -27},
	{Symbol: "q", Name: "quecto", Exponent: -30},
}
