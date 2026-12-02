package unitsglue

import (
	"slices"
	"strings"
)

// Arguments selects stated SI=(v+offset)*factor*pi^pi metadata by exact names.
// InvalidInputError names the first absent key: krate, function, then variant.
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

// FindArgument returns the first named row with SI=(v+offset)*factor*pi^pi units.
// It returns Arguments' errors, then InvalidInputError naming name.
func FindArgument(krate string, function string, variant string, name string) (*Argument, error) {
	run, err := Arguments(krate, function, variant)
	if err != nil {
		return nil, err
	}
	if i := slices.IndexFunc(run, func(r Argument) bool { return r.Name == name }); i >= 0 {
		return &run[i], nil
	}
	return nil, signatureMissing("name")
}

// CheckArgument maps caller to stated units as (value-zero)*ratio*pi^pi.
// NewConversion reports DimensionMismatchError or NoValueError for exact overflow
// or a nonrational zero point.
func CheckArgument(argument *Argument, unit *Unit) (Conversion, error) {
	return NewConversion(unit, &argument.Unit)
}

// Metadata from src/generated/signatures.rs: each function lists its variants,
// followed by role (0=input, 1=output),name,stated,expression; semicolons pair variants.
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
					fields[j] = strings.Split(field+";"+field, ";")[i]
				}
				unit, err := ParseUnit(fields[3])
				if err != nil {
					panic(err)
				}
				result = append(result, Argument{Krate: "ricemath-psychro", Function: function, Variant: variant, Role: Role(fields[0][0] - '0'), Name: fields[1], Stated: fields[2], Expression: fields[3], Unit: unit})
			}
		}
	}
	return result
}

const signatureData = `calc_from_rel_hum,ip;si|0,t_dry_bulb,degF;degC,degF;degC|0,rel_hum,1,1|0,pressure,psi;Pa,psi;Pa|1,hum_ratio,lb/lb;kg/kg,lb/lb;kg/kg|1,t_wet_bulb,degF;degC,degF;degC|1,t_dew_point,degF;degC,degF;degC|1,vap_pres,psi;Pa,psi;Pa|1,moist_air_enthalpy,Btu/lb;J/kg,Btu/lb;J/kg|1,moist_air_volume,ft3/lb;m3/kg,ft^3/lb;m^3/kg|1,degree_of_saturation,1,1
calc_from_t_dew_point,ip;si|0,t_dry_bulb,degF;degC,degF;degC|0,t_dew_point,degF;degC,degF;degC|0,pressure,psi;Pa,psi;Pa|1,hum_ratio,lb/lb;kg/kg,lb/lb;kg/kg|1,t_wet_bulb,degF;degC,degF;degC|1,rel_hum,1,1|1,vap_pres,psi;Pa,psi;Pa|1,moist_air_enthalpy,Btu/lb;J/kg,Btu/lb;J/kg|1,moist_air_volume,ft3/lb;m3/kg,ft^3/lb;m^3/kg|1,degree_of_saturation,1,1
calc_from_t_wet_bulb,ip;si|0,t_dry_bulb,degF;degC,degF;degC|0,t_wet_bulb,degF;degC,degF;degC|0,pressure,psi;Pa,psi;Pa|1,hum_ratio,lb/lb;kg/kg,lb/lb;kg/kg|1,t_dew_point,degF;degC,degF;degC|1,rel_hum,1,1|1,vap_pres,psi;Pa,psi;Pa|1,moist_air_enthalpy,Btu/lb;J/kg,Btu/lb;J/kg|1,moist_air_volume,ft3/lb;m3/kg,ft^3/lb;m^3/kg|1,degree_of_saturation,1,1
degree_of_saturation,ip;si|0,t_dry_bulb,degF;degC,degF;degC|0,hum_ratio,lb/lb;kg/kg,lb/lb;kg/kg|0,pressure,psi;Pa,psi;Pa|1,degree_of_saturation,1,1
dry_air_density,ip;si|0,t_dry_bulb,degF;degC,degF;degC|0,pressure,psi;Pa,psi;Pa|1,dry_air_density,lb/ft3;kg/m3,lb/ft^3;kg/m^3
dry_air_enthalpy,ip;si|0,t_dry_bulb,degF;degC,degF;degC|1,dry_air_enthalpy,Btu/lb;J/kg,Btu/lb;J/kg
dry_air_volume,ip;si|0,t_dry_bulb,degF;degC,degF;degC|0,pressure,psi;Pa,psi;Pa|1,dry_air_volume,ft3/lb;m3/kg,ft^3/lb;m^3/kg
hum_ratio_from_enthalpy_and_t_dry_bulb,ip;si|0,enthalpy,Btu/lb;J/kg,Btu/lb;J/kg|0,t_dry_bulb,degF;degC,degF;degC|1,hum_ratio,lb/lb;kg/kg,lb/lb;kg/kg
hum_ratio_from_rel_hum,ip;si|0,t_dry_bulb,degF;degC,degF;degC|0,rel_hum,1,1|0,pressure,psi;Pa,psi;Pa|1,hum_ratio,lb/lb;kg/kg,lb/lb;kg/kg
hum_ratio_from_specific_hum,ip;si|0,specific_hum,lb/lb;kg/kg,lb/lb;kg/kg|1,hum_ratio,lb/lb;kg/kg,lb/lb;kg/kg
hum_ratio_from_t_dew_point,ip;si|0,t_dew_point,degF;degC,degF;degC|0,pressure,psi;Pa,psi;Pa|1,hum_ratio,lb/lb;kg/kg,lb/lb;kg/kg
hum_ratio_from_t_wet_bulb,ip;si|0,t_dry_bulb,degF;degC,degF;degC|0,t_wet_bulb,degF;degC,degF;degC|0,pressure,psi;Pa,psi;Pa|1,hum_ratio,lb/lb;kg/kg,lb/lb;kg/kg
hum_ratio_from_vap_pres,ip;si|0,vap_pres,psi;Pa,psi;Pa|0,pressure,psi;Pa,psi;Pa|1,hum_ratio,lb/lb;kg/kg,lb/lb;kg/kg
moist_air_density,ip;si|0,t_dry_bulb,degF;degC,degF;degC|0,hum_ratio,lb/lb;kg/kg,lb/lb;kg/kg|0,pressure,psi;Pa,psi;Pa|1,moist_air_density,lb/ft3;kg/m3,lb/ft^3;kg/m^3
moist_air_enthalpy,ip;si|0,t_dry_bulb,degF;degC,degF;degC|0,hum_ratio,lb/lb;kg/kg,lb/lb;kg/kg|1,moist_air_enthalpy,Btu/lb;J/kg,Btu/lb;J/kg
moist_air_volume,ip;si|0,t_dry_bulb,degF;degC,degF;degC|0,hum_ratio,lb/lb;kg/kg,lb/lb;kg/kg|0,pressure,psi;Pa,psi;Pa|1,moist_air_volume,ft3/lb;m3/kg,ft^3/lb;m^3/kg
rel_hum_from_hum_ratio,ip;si|0,t_dry_bulb,degF;degC,degF;degC|0,hum_ratio,lb/lb;kg/kg,lb/lb;kg/kg|0,pressure,psi;Pa,psi;Pa|1,rel_hum,1,1
rel_hum_from_t_dew_point,ip;si|0,t_dry_bulb,degF;degC,degF;degC|0,t_dew_point,degF;degC,degF;degC|1,rel_hum,1,1
rel_hum_from_t_wet_bulb,ip;si|0,t_dry_bulb,degF;degC,degF;degC|0,t_wet_bulb,degF;degC,degF;degC|0,pressure,psi;Pa,psi;Pa|1,rel_hum,1,1
rel_hum_from_vap_pres,ip;si|0,t_dry_bulb,degF;degC,degF;degC|0,vap_pres,psi;Pa,psi;Pa|1,rel_hum,1,1
sat_air_enthalpy,ip;si|0,t_dry_bulb,degF;degC,degF;degC|0,pressure,psi;Pa,psi;Pa|1,sat_air_enthalpy,Btu/lb;J/kg,Btu/lb;J/kg
sat_hum_ratio,ip;si|0,t_dry_bulb,degF;degC,degF;degC|0,pressure,psi;Pa,psi;Pa|1,sat_hum_ratio,lb/lb;kg/kg,lb/lb;kg/kg
sat_vap_pres,ip;si|0,t_dry_bulb,degF;degC,degF;degC|1,sat_vap_pres,psi;Pa,psi;Pa
sea_level_pressure,ip;si|0,station_pressure,psi;Pa,psi;Pa|0,altitude,ft;m,ft;m|0,t_dry_bulb,degF;degC,degF;degC|1,sea_level_pressure,psi;Pa,psi;Pa
specific_hum_from_hum_ratio,ip;si|0,hum_ratio,lb/lb;kg/kg,lb/lb;kg/kg|1,specific_hum,lb/lb;kg/kg,lb/lb;kg/kg
standard_atm_pressure,ip;si|0,altitude,ft;m,ft;m|1,standard_atm_pressure,psi;Pa,psi;Pa
standard_atm_temperature,ip;si|0,altitude,ft;m,ft;m|1,standard_atm_temperature,degF;degC,degF;degC
station_pressure,ip;si|0,sea_level_pressure,psi;Pa,psi;Pa|0,altitude,ft;m,ft;m|0,t_dry_bulb,degF;degC,degF;degC|1,station_pressure,psi;Pa,psi;Pa
t_celsius_from_t_kelvin,si|0,t_kelvin,K,K|1,t_celsius,degC,degC
t_dew_point_from_hum_ratio,ip;si|0,t_dry_bulb,degF;degC,degF;degC|0,hum_ratio,lb/lb;kg/kg,lb/lb;kg/kg|0,pressure,psi;Pa,psi;Pa|1,t_dew_point,degF;degC,degF;degC
t_dew_point_from_rel_hum,ip;si|0,t_dry_bulb,degF;degC,degF;degC|0,rel_hum,1,1|1,t_dew_point,degF;degC,degF;degC
t_dew_point_from_t_wet_bulb,ip;si|0,t_dry_bulb,degF;degC,degF;degC|0,t_wet_bulb,degF;degC,degF;degC|0,pressure,psi;Pa,psi;Pa|1,t_dew_point,degF;degC,degF;degC
t_dew_point_from_vap_pres,ip;si|0,t_dry_bulb,degF;degC,degF;degC|0,vap_pres,psi;Pa,psi;Pa|1,t_dew_point,degF;degC,degF;degC
t_dry_bulb_from_enthalpy_and_hum_ratio,ip;si|0,enthalpy,Btu/lb;J/kg,Btu/lb;J/kg|0,hum_ratio,lb/lb;kg/kg,lb/lb;kg/kg|1,t_dry_bulb,degF;degC,degF;degC
t_dry_bulb_from_moist_air_volume_and_hum_ratio,ip;si|0,volume,ft3/lb;m3/kg,ft^3/lb;m^3/kg|0,hum_ratio,lb/lb;kg/kg,lb/lb;kg/kg|0,pressure,psi;Pa,psi;Pa|1,t_dry_bulb,degF;degC,degF;degC
t_fahrenheit_from_t_rankine,ip|0,t_rankine,degR,degR|1,t_fahrenheit,degF,degF
t_kelvin_from_t_celsius,si|0,t_celsius,degC,degC|1,t_kelvin,K,K
t_rankine_from_t_fahrenheit,ip|0,t_fahrenheit,degF,degF|1,t_rankine,degR,degR
t_wet_bulb_from_hum_ratio,ip;si|0,t_dry_bulb,degF;degC,degF;degC|0,hum_ratio,lb/lb;kg/kg,lb/lb;kg/kg|0,pressure,psi;Pa,psi;Pa|1,t_wet_bulb,degF;degC,degF;degC
t_wet_bulb_from_rel_hum,ip;si|0,t_dry_bulb,degF;degC,degF;degC|0,rel_hum,1,1|0,pressure,psi;Pa,psi;Pa|1,t_wet_bulb,degF;degC,degF;degC
t_wet_bulb_from_t_dew_point,ip;si|0,t_dry_bulb,degF;degC,degF;degC|0,t_dew_point,degF;degC,degF;degC|0,pressure,psi;Pa,psi;Pa|1,t_wet_bulb,degF;degC,degF;degC
vap_pres_from_hum_ratio,ip;si|0,hum_ratio,lb/lb;kg/kg,lb/lb;kg/kg|0,pressure,psi;Pa,psi;Pa|1,vap_pres,psi;Pa,psi;Pa
vap_pres_from_rel_hum,ip;si|0,t_dry_bulb,degF;degC,degF;degC|0,rel_hum,1,1|1,vap_pres,psi;Pa,psi;Pa
vap_pres_from_t_dew_point,ip;si|0,t_dew_point,degF;degC,degF;degC|1,vap_pres,psi;Pa,psi;Pa
vapor_pressure_deficit,ip;si|0,t_dry_bulb,degF;degC,degF;degC|0,hum_ratio,lb/lb;kg/kg,lb/lb;kg/kg|0,pressure,psi;Pa,psi;Pa|1,vapor_pressure_deficit,psi;Pa,psi;Pa`
