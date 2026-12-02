package unitsglue

import (
	"slices"
	"strings"
)

// Arguments returns the contiguous table run for the exact crate, function and
// variant. These metadata select stated units with SI = (v+offset)*factor*pi^pi.
// InvalidInputError names krate, then function, then variant when absent within
// the preceding selection; names are case and whitespace sensitive.
func Arguments(krate string, function string, variant string) ([]Argument, error) {
	run := signatureArguments
	for i, key := range []string{krate, function, variant} {
		matches := func(r Argument) bool { return []string{r.Krate, r.Function, r.Variant}[i] == key }
		first := slices.IndexFunc(run, matches)
		if first < 0 {
			return nil, signatureMissing([]string{"krate", "function", "variant"}[i])
		}
		run = run[first:]
		if end := slices.IndexFunc(run, func(r Argument) bool { return !matches(r) }); end >= 0 {
			run = run[:end]
		}
	}
	return run, nil
}

func signatureMissing(name string) error {
	return &InvalidInputError{Name: name, Reason: "not in the signature table"}
}

// FindArgument returns the first exact name in Arguments' run, preserving table
// order for repeated names. The returned unit maps to SI = (v+offset)*factor*pi^pi.
// It returns Arguments' errors first, then InvalidInputError naming name.
func FindArgument(krate string, function string, variant string, name string) (*Argument, error) {
	run, err := Arguments(krate, function, variant)
	if err != nil {
		return nil, err
	}
	for i := range run {
		if run[i].Name == name {
			return &run[i], nil
		}
	}
	return nil, signatureMissing("name")
}

// CheckArgument maps the caller unit to the argument's stated unit as
// valueTo = (valueFrom-zero)*ratio*pi^pi. DimensionMismatchError rejects differing
// SI dimensions; NoValueError reports exact i128 overflow or a nonrational zero,
// in the order and with the arithmetic of NewConversion.
func CheckArgument(argument *Argument, unit *Unit) (Conversion, error) {
	return NewConversion(unit, &argument.Unit)
}

// Metadata from src/generated/signatures.rs: each function lists its variants,
// followed by role,name,stated,expression entries. Semicolons pair variant values.
var signatureArguments = makeSignatureArguments()

func makeSignatureArguments() []Argument {
	result := make([]Argument, 0, 314)
	for _, line := range strings.Split(signatureData, "\n") {
		entries := strings.Split(line, "|")
		function, variants, _ := strings.Cut(entries[0], ",")
		for i, variant := range strings.Split(variants, ";") {
			for _, entry := range entries[1:] {
				fields := strings.Split(entry, ",")
				for j, field := range fields {
					if values := strings.Split(field, ";"); len(values) > 1 {
						fields[j] = values[i]
					}
				}
				role := RoleInput
				if fields[0] == "output" {
					role = RoleOutput
				}
				unit, err := ParseUnit(fields[3])
				if err != nil {
					panic(err)
				}
				result = append(result, Argument{Krate: "ricemath-psychro", Function: function, Variant: variant, Role: role, Name: fields[1], Stated: fields[2], Expression: fields[3], Unit: unit})
			}
		}
	}
	return result
}

const signatureData = `calc_from_rel_hum,ip;si|input,t_dry_bulb,degF;degC,degF;degC|input,rel_hum,1,1|input,pressure,psi;Pa,psi;Pa|output,hum_ratio,lb/lb;kg/kg,lb/lb;kg/kg|output,t_wet_bulb,degF;degC,degF;degC|output,t_dew_point,degF;degC,degF;degC|output,vap_pres,psi;Pa,psi;Pa|output,moist_air_enthalpy,Btu/lb;J/kg,Btu/lb;J/kg|output,moist_air_volume,ft3/lb;m3/kg,ft^3/lb;m^3/kg|output,degree_of_saturation,1,1
calc_from_t_dew_point,ip;si|input,t_dry_bulb,degF;degC,degF;degC|input,t_dew_point,degF;degC,degF;degC|input,pressure,psi;Pa,psi;Pa|output,hum_ratio,lb/lb;kg/kg,lb/lb;kg/kg|output,t_wet_bulb,degF;degC,degF;degC|output,rel_hum,1,1|output,vap_pres,psi;Pa,psi;Pa|output,moist_air_enthalpy,Btu/lb;J/kg,Btu/lb;J/kg|output,moist_air_volume,ft3/lb;m3/kg,ft^3/lb;m^3/kg|output,degree_of_saturation,1,1
calc_from_t_wet_bulb,ip;si|input,t_dry_bulb,degF;degC,degF;degC|input,t_wet_bulb,degF;degC,degF;degC|input,pressure,psi;Pa,psi;Pa|output,hum_ratio,lb/lb;kg/kg,lb/lb;kg/kg|output,t_dew_point,degF;degC,degF;degC|output,rel_hum,1,1|output,vap_pres,psi;Pa,psi;Pa|output,moist_air_enthalpy,Btu/lb;J/kg,Btu/lb;J/kg|output,moist_air_volume,ft3/lb;m3/kg,ft^3/lb;m^3/kg|output,degree_of_saturation,1,1
degree_of_saturation,ip;si|input,t_dry_bulb,degF;degC,degF;degC|input,hum_ratio,lb/lb;kg/kg,lb/lb;kg/kg|input,pressure,psi;Pa,psi;Pa|output,degree_of_saturation,1,1
dry_air_density,ip;si|input,t_dry_bulb,degF;degC,degF;degC|input,pressure,psi;Pa,psi;Pa|output,dry_air_density,lb/ft3;kg/m3,lb/ft^3;kg/m^3
dry_air_enthalpy,ip;si|input,t_dry_bulb,degF;degC,degF;degC|output,dry_air_enthalpy,Btu/lb;J/kg,Btu/lb;J/kg
dry_air_volume,ip;si|input,t_dry_bulb,degF;degC,degF;degC|input,pressure,psi;Pa,psi;Pa|output,dry_air_volume,ft3/lb;m3/kg,ft^3/lb;m^3/kg
hum_ratio_from_enthalpy_and_t_dry_bulb,ip;si|input,enthalpy,Btu/lb;J/kg,Btu/lb;J/kg|input,t_dry_bulb,degF;degC,degF;degC|output,hum_ratio,lb/lb;kg/kg,lb/lb;kg/kg
hum_ratio_from_rel_hum,ip;si|input,t_dry_bulb,degF;degC,degF;degC|input,rel_hum,1,1|input,pressure,psi;Pa,psi;Pa|output,hum_ratio,lb/lb;kg/kg,lb/lb;kg/kg
hum_ratio_from_specific_hum,ip;si|input,specific_hum,lb/lb;kg/kg,lb/lb;kg/kg|output,hum_ratio,lb/lb;kg/kg,lb/lb;kg/kg
hum_ratio_from_t_dew_point,ip;si|input,t_dew_point,degF;degC,degF;degC|input,pressure,psi;Pa,psi;Pa|output,hum_ratio,lb/lb;kg/kg,lb/lb;kg/kg
hum_ratio_from_t_wet_bulb,ip;si|input,t_dry_bulb,degF;degC,degF;degC|input,t_wet_bulb,degF;degC,degF;degC|input,pressure,psi;Pa,psi;Pa|output,hum_ratio,lb/lb;kg/kg,lb/lb;kg/kg
hum_ratio_from_vap_pres,ip;si|input,vap_pres,psi;Pa,psi;Pa|input,pressure,psi;Pa,psi;Pa|output,hum_ratio,lb/lb;kg/kg,lb/lb;kg/kg
moist_air_density,ip;si|input,t_dry_bulb,degF;degC,degF;degC|input,hum_ratio,lb/lb;kg/kg,lb/lb;kg/kg|input,pressure,psi;Pa,psi;Pa|output,moist_air_density,lb/ft3;kg/m3,lb/ft^3;kg/m^3
moist_air_enthalpy,ip;si|input,t_dry_bulb,degF;degC,degF;degC|input,hum_ratio,lb/lb;kg/kg,lb/lb;kg/kg|output,moist_air_enthalpy,Btu/lb;J/kg,Btu/lb;J/kg
moist_air_volume,ip;si|input,t_dry_bulb,degF;degC,degF;degC|input,hum_ratio,lb/lb;kg/kg,lb/lb;kg/kg|input,pressure,psi;Pa,psi;Pa|output,moist_air_volume,ft3/lb;m3/kg,ft^3/lb;m^3/kg
rel_hum_from_hum_ratio,ip;si|input,t_dry_bulb,degF;degC,degF;degC|input,hum_ratio,lb/lb;kg/kg,lb/lb;kg/kg|input,pressure,psi;Pa,psi;Pa|output,rel_hum,1,1
rel_hum_from_t_dew_point,ip;si|input,t_dry_bulb,degF;degC,degF;degC|input,t_dew_point,degF;degC,degF;degC|output,rel_hum,1,1
rel_hum_from_t_wet_bulb,ip;si|input,t_dry_bulb,degF;degC,degF;degC|input,t_wet_bulb,degF;degC,degF;degC|input,pressure,psi;Pa,psi;Pa|output,rel_hum,1,1
rel_hum_from_vap_pres,ip;si|input,t_dry_bulb,degF;degC,degF;degC|input,vap_pres,psi;Pa,psi;Pa|output,rel_hum,1,1
sat_air_enthalpy,ip;si|input,t_dry_bulb,degF;degC,degF;degC|input,pressure,psi;Pa,psi;Pa|output,sat_air_enthalpy,Btu/lb;J/kg,Btu/lb;J/kg
sat_hum_ratio,ip;si|input,t_dry_bulb,degF;degC,degF;degC|input,pressure,psi;Pa,psi;Pa|output,sat_hum_ratio,lb/lb;kg/kg,lb/lb;kg/kg
sat_vap_pres,ip;si|input,t_dry_bulb,degF;degC,degF;degC|output,sat_vap_pres,psi;Pa,psi;Pa
sea_level_pressure,ip;si|input,station_pressure,psi;Pa,psi;Pa|input,altitude,ft;m,ft;m|input,t_dry_bulb,degF;degC,degF;degC|output,sea_level_pressure,psi;Pa,psi;Pa
specific_hum_from_hum_ratio,ip;si|input,hum_ratio,lb/lb;kg/kg,lb/lb;kg/kg|output,specific_hum,lb/lb;kg/kg,lb/lb;kg/kg
standard_atm_pressure,ip;si|input,altitude,ft;m,ft;m|output,standard_atm_pressure,psi;Pa,psi;Pa
standard_atm_temperature,ip;si|input,altitude,ft;m,ft;m|output,standard_atm_temperature,degF;degC,degF;degC
station_pressure,ip;si|input,sea_level_pressure,psi;Pa,psi;Pa|input,altitude,ft;m,ft;m|input,t_dry_bulb,degF;degC,degF;degC|output,station_pressure,psi;Pa,psi;Pa
t_celsius_from_t_kelvin,si|input,t_kelvin,K,K|output,t_celsius,degC,degC
t_dew_point_from_hum_ratio,ip;si|input,t_dry_bulb,degF;degC,degF;degC|input,hum_ratio,lb/lb;kg/kg,lb/lb;kg/kg|input,pressure,psi;Pa,psi;Pa|output,t_dew_point,degF;degC,degF;degC
t_dew_point_from_rel_hum,ip;si|input,t_dry_bulb,degF;degC,degF;degC|input,rel_hum,1,1|output,t_dew_point,degF;degC,degF;degC
t_dew_point_from_t_wet_bulb,ip;si|input,t_dry_bulb,degF;degC,degF;degC|input,t_wet_bulb,degF;degC,degF;degC|input,pressure,psi;Pa,psi;Pa|output,t_dew_point,degF;degC,degF;degC
t_dew_point_from_vap_pres,ip;si|input,t_dry_bulb,degF;degC,degF;degC|input,vap_pres,psi;Pa,psi;Pa|output,t_dew_point,degF;degC,degF;degC
t_dry_bulb_from_enthalpy_and_hum_ratio,ip;si|input,enthalpy,Btu/lb;J/kg,Btu/lb;J/kg|input,hum_ratio,lb/lb;kg/kg,lb/lb;kg/kg|output,t_dry_bulb,degF;degC,degF;degC
t_dry_bulb_from_moist_air_volume_and_hum_ratio,ip;si|input,volume,ft3/lb;m3/kg,ft^3/lb;m^3/kg|input,hum_ratio,lb/lb;kg/kg,lb/lb;kg/kg|input,pressure,psi;Pa,psi;Pa|output,t_dry_bulb,degF;degC,degF;degC
t_fahrenheit_from_t_rankine,ip|input,t_rankine,degR,degR|output,t_fahrenheit,degF,degF
t_kelvin_from_t_celsius,si|input,t_celsius,degC,degC|output,t_kelvin,K,K
t_rankine_from_t_fahrenheit,ip|input,t_fahrenheit,degF,degF|output,t_rankine,degR,degR
t_wet_bulb_from_hum_ratio,ip;si|input,t_dry_bulb,degF;degC,degF;degC|input,hum_ratio,lb/lb;kg/kg,lb/lb;kg/kg|input,pressure,psi;Pa,psi;Pa|output,t_wet_bulb,degF;degC,degF;degC
t_wet_bulb_from_rel_hum,ip;si|input,t_dry_bulb,degF;degC,degF;degC|input,rel_hum,1,1|input,pressure,psi;Pa,psi;Pa|output,t_wet_bulb,degF;degC,degF;degC
t_wet_bulb_from_t_dew_point,ip;si|input,t_dry_bulb,degF;degC,degF;degC|input,t_dew_point,degF;degC,degF;degC|input,pressure,psi;Pa,psi;Pa|output,t_wet_bulb,degF;degC,degF;degC
vap_pres_from_hum_ratio,ip;si|input,hum_ratio,lb/lb;kg/kg,lb/lb;kg/kg|input,pressure,psi;Pa,psi;Pa|output,vap_pres,psi;Pa,psi;Pa
vap_pres_from_rel_hum,ip;si|input,t_dry_bulb,degF;degC,degF;degC|input,rel_hum,1,1|output,vap_pres,psi;Pa,psi;Pa
vap_pres_from_t_dew_point,ip;si|input,t_dew_point,degF;degC,degF;degC|output,vap_pres,psi;Pa,psi;Pa
vapor_pressure_deficit,ip;si|input,t_dry_bulb,degF;degC,degF;degC|input,hum_ratio,lb/lb;kg/kg,lb/lb;kg/kg|input,pressure,psi;Pa,psi;Pa|output,vapor_pressure_deficit,psi;Pa,psi;Pa`
