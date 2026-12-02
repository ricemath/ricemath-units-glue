package unitsglue

import "strings"

// Arguments returns the contiguous table run for the exact crate, function and
// variant. These metadata select stated units with SI = (v+offset)*factor*pi^pi.
// InvalidInputError names krate, then function, then variant when absent within
// the preceding selection; names are case and whitespace sensitive.
func Arguments(krate string, function string, variant string) ([]Argument, error) {
	haveCrate, haveFunction := false, false
	start, end := -1, -1
	for i, row := range signatureArguments {
		if row.Krate != krate {
			continue
		}
		haveCrate = true
		if row.Function != function {
			continue
		}
		haveFunction = true
		if row.Variant != variant {
			continue
		}
		if start < 0 {
			start = i
		}
		end = i + 1
	}
	name := "variant"
	if !haveCrate {
		name = "krate"
	} else if !haveFunction {
		name = "function"
	}
	if start < 0 {
		return nil, signatureMissing(name)
	}
	return signatureArguments[start:end], nil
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

// The compact metadata below comes from src/generated/signatures.rs. One line
// is a contiguous run; each entry is role,name,stated,expression in table order.
// Unit expressions are evaluated once; library calls require no repository files.
var signatureArguments = makeSignatureArguments()

func makeSignatureArguments() []Argument {
	result := make([]Argument, 0, 314)
	for _, line := range strings.Split(signatureData, "\n") {
		if line == "" {
			continue
		}
		entries := strings.Split(line, "|")
		key := strings.Split(entries[0], ",")
		for _, entry := range entries[1:] {
			fields := strings.Split(entry, ",")
			role := RoleInput
			if fields[0] == "output" {
				role = RoleOutput
			}
			unit, err := ParseUnit(fields[3])
			if err != nil {
				panic(err)
			}
			result = append(result, Argument{Krate: key[0], Function: key[1], Variant: key[2], Role: role, Name: fields[1], Stated: fields[2], Expression: fields[3], Unit: unit})
		}
	}
	return result
}

const signatureData = `
ricemath-psychro,calc_from_rel_hum,ip|input,t_dry_bulb,degF,degF|input,rel_hum,1,1|input,pressure,psi,psi|output,hum_ratio,lb/lb,lb/lb|output,t_wet_bulb,degF,degF|output,t_dew_point,degF,degF|output,vap_pres,psi,psi|output,moist_air_enthalpy,Btu/lb,Btu/lb|output,moist_air_volume,ft3/lb,ft^3/lb|output,degree_of_saturation,1,1
ricemath-psychro,calc_from_rel_hum,si|input,t_dry_bulb,degC,degC|input,rel_hum,1,1|input,pressure,Pa,Pa|output,hum_ratio,kg/kg,kg/kg|output,t_wet_bulb,degC,degC|output,t_dew_point,degC,degC|output,vap_pres,Pa,Pa|output,moist_air_enthalpy,J/kg,J/kg|output,moist_air_volume,m3/kg,m^3/kg|output,degree_of_saturation,1,1
ricemath-psychro,calc_from_t_dew_point,ip|input,t_dry_bulb,degF,degF|input,t_dew_point,degF,degF|input,pressure,psi,psi|output,hum_ratio,lb/lb,lb/lb|output,t_wet_bulb,degF,degF|output,rel_hum,1,1|output,vap_pres,psi,psi|output,moist_air_enthalpy,Btu/lb,Btu/lb|output,moist_air_volume,ft3/lb,ft^3/lb|output,degree_of_saturation,1,1
ricemath-psychro,calc_from_t_dew_point,si|input,t_dry_bulb,degC,degC|input,t_dew_point,degC,degC|input,pressure,Pa,Pa|output,hum_ratio,kg/kg,kg/kg|output,t_wet_bulb,degC,degC|output,rel_hum,1,1|output,vap_pres,Pa,Pa|output,moist_air_enthalpy,J/kg,J/kg|output,moist_air_volume,m3/kg,m^3/kg|output,degree_of_saturation,1,1
ricemath-psychro,calc_from_t_wet_bulb,ip|input,t_dry_bulb,degF,degF|input,t_wet_bulb,degF,degF|input,pressure,psi,psi|output,hum_ratio,lb/lb,lb/lb|output,t_dew_point,degF,degF|output,rel_hum,1,1|output,vap_pres,psi,psi|output,moist_air_enthalpy,Btu/lb,Btu/lb|output,moist_air_volume,ft3/lb,ft^3/lb|output,degree_of_saturation,1,1
ricemath-psychro,calc_from_t_wet_bulb,si|input,t_dry_bulb,degC,degC|input,t_wet_bulb,degC,degC|input,pressure,Pa,Pa|output,hum_ratio,kg/kg,kg/kg|output,t_dew_point,degC,degC|output,rel_hum,1,1|output,vap_pres,Pa,Pa|output,moist_air_enthalpy,J/kg,J/kg|output,moist_air_volume,m3/kg,m^3/kg|output,degree_of_saturation,1,1
ricemath-psychro,degree_of_saturation,ip|input,t_dry_bulb,degF,degF|input,hum_ratio,lb/lb,lb/lb|input,pressure,psi,psi|output,degree_of_saturation,1,1
ricemath-psychro,degree_of_saturation,si|input,t_dry_bulb,degC,degC|input,hum_ratio,kg/kg,kg/kg|input,pressure,Pa,Pa|output,degree_of_saturation,1,1
ricemath-psychro,dry_air_density,ip|input,t_dry_bulb,degF,degF|input,pressure,psi,psi|output,dry_air_density,lb/ft3,lb/ft^3
ricemath-psychro,dry_air_density,si|input,t_dry_bulb,degC,degC|input,pressure,Pa,Pa|output,dry_air_density,kg/m3,kg/m^3
ricemath-psychro,dry_air_enthalpy,ip|input,t_dry_bulb,degF,degF|output,dry_air_enthalpy,Btu/lb,Btu/lb
ricemath-psychro,dry_air_enthalpy,si|input,t_dry_bulb,degC,degC|output,dry_air_enthalpy,J/kg,J/kg
ricemath-psychro,dry_air_volume,ip|input,t_dry_bulb,degF,degF|input,pressure,psi,psi|output,dry_air_volume,ft3/lb,ft^3/lb
ricemath-psychro,dry_air_volume,si|input,t_dry_bulb,degC,degC|input,pressure,Pa,Pa|output,dry_air_volume,m3/kg,m^3/kg
ricemath-psychro,hum_ratio_from_enthalpy_and_t_dry_bulb,ip|input,enthalpy,Btu/lb,Btu/lb|input,t_dry_bulb,degF,degF|output,hum_ratio,lb/lb,lb/lb
ricemath-psychro,hum_ratio_from_enthalpy_and_t_dry_bulb,si|input,enthalpy,J/kg,J/kg|input,t_dry_bulb,degC,degC|output,hum_ratio,kg/kg,kg/kg
ricemath-psychro,hum_ratio_from_rel_hum,ip|input,t_dry_bulb,degF,degF|input,rel_hum,1,1|input,pressure,psi,psi|output,hum_ratio,lb/lb,lb/lb
ricemath-psychro,hum_ratio_from_rel_hum,si|input,t_dry_bulb,degC,degC|input,rel_hum,1,1|input,pressure,Pa,Pa|output,hum_ratio,kg/kg,kg/kg
ricemath-psychro,hum_ratio_from_specific_hum,ip|input,specific_hum,lb/lb,lb/lb|output,hum_ratio,lb/lb,lb/lb
ricemath-psychro,hum_ratio_from_specific_hum,si|input,specific_hum,kg/kg,kg/kg|output,hum_ratio,kg/kg,kg/kg
ricemath-psychro,hum_ratio_from_t_dew_point,ip|input,t_dew_point,degF,degF|input,pressure,psi,psi|output,hum_ratio,lb/lb,lb/lb
ricemath-psychro,hum_ratio_from_t_dew_point,si|input,t_dew_point,degC,degC|input,pressure,Pa,Pa|output,hum_ratio,kg/kg,kg/kg
ricemath-psychro,hum_ratio_from_t_wet_bulb,ip|input,t_dry_bulb,degF,degF|input,t_wet_bulb,degF,degF|input,pressure,psi,psi|output,hum_ratio,lb/lb,lb/lb
ricemath-psychro,hum_ratio_from_t_wet_bulb,si|input,t_dry_bulb,degC,degC|input,t_wet_bulb,degC,degC|input,pressure,Pa,Pa|output,hum_ratio,kg/kg,kg/kg
ricemath-psychro,hum_ratio_from_vap_pres,ip|input,vap_pres,psi,psi|input,pressure,psi,psi|output,hum_ratio,lb/lb,lb/lb
ricemath-psychro,hum_ratio_from_vap_pres,si|input,vap_pres,Pa,Pa|input,pressure,Pa,Pa|output,hum_ratio,kg/kg,kg/kg
ricemath-psychro,moist_air_density,ip|input,t_dry_bulb,degF,degF|input,hum_ratio,lb/lb,lb/lb|input,pressure,psi,psi|output,moist_air_density,lb/ft3,lb/ft^3
ricemath-psychro,moist_air_density,si|input,t_dry_bulb,degC,degC|input,hum_ratio,kg/kg,kg/kg|input,pressure,Pa,Pa|output,moist_air_density,kg/m3,kg/m^3
ricemath-psychro,moist_air_enthalpy,ip|input,t_dry_bulb,degF,degF|input,hum_ratio,lb/lb,lb/lb|output,moist_air_enthalpy,Btu/lb,Btu/lb
ricemath-psychro,moist_air_enthalpy,si|input,t_dry_bulb,degC,degC|input,hum_ratio,kg/kg,kg/kg|output,moist_air_enthalpy,J/kg,J/kg
ricemath-psychro,moist_air_volume,ip|input,t_dry_bulb,degF,degF|input,hum_ratio,lb/lb,lb/lb|input,pressure,psi,psi|output,moist_air_volume,ft3/lb,ft^3/lb
ricemath-psychro,moist_air_volume,si|input,t_dry_bulb,degC,degC|input,hum_ratio,kg/kg,kg/kg|input,pressure,Pa,Pa|output,moist_air_volume,m3/kg,m^3/kg
ricemath-psychro,rel_hum_from_hum_ratio,ip|input,t_dry_bulb,degF,degF|input,hum_ratio,lb/lb,lb/lb|input,pressure,psi,psi|output,rel_hum,1,1
ricemath-psychro,rel_hum_from_hum_ratio,si|input,t_dry_bulb,degC,degC|input,hum_ratio,kg/kg,kg/kg|input,pressure,Pa,Pa|output,rel_hum,1,1
ricemath-psychro,rel_hum_from_t_dew_point,ip|input,t_dry_bulb,degF,degF|input,t_dew_point,degF,degF|output,rel_hum,1,1
ricemath-psychro,rel_hum_from_t_dew_point,si|input,t_dry_bulb,degC,degC|input,t_dew_point,degC,degC|output,rel_hum,1,1
ricemath-psychro,rel_hum_from_t_wet_bulb,ip|input,t_dry_bulb,degF,degF|input,t_wet_bulb,degF,degF|input,pressure,psi,psi|output,rel_hum,1,1
ricemath-psychro,rel_hum_from_t_wet_bulb,si|input,t_dry_bulb,degC,degC|input,t_wet_bulb,degC,degC|input,pressure,Pa,Pa|output,rel_hum,1,1
ricemath-psychro,rel_hum_from_vap_pres,ip|input,t_dry_bulb,degF,degF|input,vap_pres,psi,psi|output,rel_hum,1,1
ricemath-psychro,rel_hum_from_vap_pres,si|input,t_dry_bulb,degC,degC|input,vap_pres,Pa,Pa|output,rel_hum,1,1
ricemath-psychro,sat_air_enthalpy,ip|input,t_dry_bulb,degF,degF|input,pressure,psi,psi|output,sat_air_enthalpy,Btu/lb,Btu/lb
ricemath-psychro,sat_air_enthalpy,si|input,t_dry_bulb,degC,degC|input,pressure,Pa,Pa|output,sat_air_enthalpy,J/kg,J/kg
ricemath-psychro,sat_hum_ratio,ip|input,t_dry_bulb,degF,degF|input,pressure,psi,psi|output,sat_hum_ratio,lb/lb,lb/lb
ricemath-psychro,sat_hum_ratio,si|input,t_dry_bulb,degC,degC|input,pressure,Pa,Pa|output,sat_hum_ratio,kg/kg,kg/kg
ricemath-psychro,sat_vap_pres,ip|input,t_dry_bulb,degF,degF|output,sat_vap_pres,psi,psi
ricemath-psychro,sat_vap_pres,si|input,t_dry_bulb,degC,degC|output,sat_vap_pres,Pa,Pa
ricemath-psychro,sea_level_pressure,ip|input,station_pressure,psi,psi|input,altitude,ft,ft|input,t_dry_bulb,degF,degF|output,sea_level_pressure,psi,psi
ricemath-psychro,sea_level_pressure,si|input,station_pressure,Pa,Pa|input,altitude,m,m|input,t_dry_bulb,degC,degC|output,sea_level_pressure,Pa,Pa
ricemath-psychro,specific_hum_from_hum_ratio,ip|input,hum_ratio,lb/lb,lb/lb|output,specific_hum,lb/lb,lb/lb
ricemath-psychro,specific_hum_from_hum_ratio,si|input,hum_ratio,kg/kg,kg/kg|output,specific_hum,kg/kg,kg/kg
ricemath-psychro,standard_atm_pressure,ip|input,altitude,ft,ft|output,standard_atm_pressure,psi,psi
ricemath-psychro,standard_atm_pressure,si|input,altitude,m,m|output,standard_atm_pressure,Pa,Pa
ricemath-psychro,standard_atm_temperature,ip|input,altitude,ft,ft|output,standard_atm_temperature,degF,degF
ricemath-psychro,standard_atm_temperature,si|input,altitude,m,m|output,standard_atm_temperature,degC,degC
ricemath-psychro,station_pressure,ip|input,sea_level_pressure,psi,psi|input,altitude,ft,ft|input,t_dry_bulb,degF,degF|output,station_pressure,psi,psi
ricemath-psychro,station_pressure,si|input,sea_level_pressure,Pa,Pa|input,altitude,m,m|input,t_dry_bulb,degC,degC|output,station_pressure,Pa,Pa
ricemath-psychro,t_celsius_from_t_kelvin,si|input,t_kelvin,K,K|output,t_celsius,degC,degC
ricemath-psychro,t_dew_point_from_hum_ratio,ip|input,t_dry_bulb,degF,degF|input,hum_ratio,lb/lb,lb/lb|input,pressure,psi,psi|output,t_dew_point,degF,degF
ricemath-psychro,t_dew_point_from_hum_ratio,si|input,t_dry_bulb,degC,degC|input,hum_ratio,kg/kg,kg/kg|input,pressure,Pa,Pa|output,t_dew_point,degC,degC
ricemath-psychro,t_dew_point_from_rel_hum,ip|input,t_dry_bulb,degF,degF|input,rel_hum,1,1|output,t_dew_point,degF,degF
ricemath-psychro,t_dew_point_from_rel_hum,si|input,t_dry_bulb,degC,degC|input,rel_hum,1,1|output,t_dew_point,degC,degC
ricemath-psychro,t_dew_point_from_t_wet_bulb,ip|input,t_dry_bulb,degF,degF|input,t_wet_bulb,degF,degF|input,pressure,psi,psi|output,t_dew_point,degF,degF
ricemath-psychro,t_dew_point_from_t_wet_bulb,si|input,t_dry_bulb,degC,degC|input,t_wet_bulb,degC,degC|input,pressure,Pa,Pa|output,t_dew_point,degC,degC
ricemath-psychro,t_dew_point_from_vap_pres,ip|input,t_dry_bulb,degF,degF|input,vap_pres,psi,psi|output,t_dew_point,degF,degF
ricemath-psychro,t_dew_point_from_vap_pres,si|input,t_dry_bulb,degC,degC|input,vap_pres,Pa,Pa|output,t_dew_point,degC,degC
ricemath-psychro,t_dry_bulb_from_enthalpy_and_hum_ratio,ip|input,enthalpy,Btu/lb,Btu/lb|input,hum_ratio,lb/lb,lb/lb|output,t_dry_bulb,degF,degF
ricemath-psychro,t_dry_bulb_from_enthalpy_and_hum_ratio,si|input,enthalpy,J/kg,J/kg|input,hum_ratio,kg/kg,kg/kg|output,t_dry_bulb,degC,degC
ricemath-psychro,t_dry_bulb_from_moist_air_volume_and_hum_ratio,ip|input,volume,ft3/lb,ft^3/lb|input,hum_ratio,lb/lb,lb/lb|input,pressure,psi,psi|output,t_dry_bulb,degF,degF
ricemath-psychro,t_dry_bulb_from_moist_air_volume_and_hum_ratio,si|input,volume,m3/kg,m^3/kg|input,hum_ratio,kg/kg,kg/kg|input,pressure,Pa,Pa|output,t_dry_bulb,degC,degC
ricemath-psychro,t_fahrenheit_from_t_rankine,ip|input,t_rankine,degR,degR|output,t_fahrenheit,degF,degF
ricemath-psychro,t_kelvin_from_t_celsius,si|input,t_celsius,degC,degC|output,t_kelvin,K,K
ricemath-psychro,t_rankine_from_t_fahrenheit,ip|input,t_fahrenheit,degF,degF|output,t_rankine,degR,degR
ricemath-psychro,t_wet_bulb_from_hum_ratio,ip|input,t_dry_bulb,degF,degF|input,hum_ratio,lb/lb,lb/lb|input,pressure,psi,psi|output,t_wet_bulb,degF,degF
ricemath-psychro,t_wet_bulb_from_hum_ratio,si|input,t_dry_bulb,degC,degC|input,hum_ratio,kg/kg,kg/kg|input,pressure,Pa,Pa|output,t_wet_bulb,degC,degC
ricemath-psychro,t_wet_bulb_from_rel_hum,ip|input,t_dry_bulb,degF,degF|input,rel_hum,1,1|input,pressure,psi,psi|output,t_wet_bulb,degF,degF
ricemath-psychro,t_wet_bulb_from_rel_hum,si|input,t_dry_bulb,degC,degC|input,rel_hum,1,1|input,pressure,Pa,Pa|output,t_wet_bulb,degC,degC
ricemath-psychro,t_wet_bulb_from_t_dew_point,ip|input,t_dry_bulb,degF,degF|input,t_dew_point,degF,degF|input,pressure,psi,psi|output,t_wet_bulb,degF,degF
ricemath-psychro,t_wet_bulb_from_t_dew_point,si|input,t_dry_bulb,degC,degC|input,t_dew_point,degC,degC|input,pressure,Pa,Pa|output,t_wet_bulb,degC,degC
ricemath-psychro,vap_pres_from_hum_ratio,ip|input,hum_ratio,lb/lb,lb/lb|input,pressure,psi,psi|output,vap_pres,psi,psi
ricemath-psychro,vap_pres_from_hum_ratio,si|input,hum_ratio,kg/kg,kg/kg|input,pressure,Pa,Pa|output,vap_pres,Pa,Pa
ricemath-psychro,vap_pres_from_rel_hum,ip|input,t_dry_bulb,degF,degF|input,rel_hum,1,1|output,vap_pres,psi,psi
ricemath-psychro,vap_pres_from_rel_hum,si|input,t_dry_bulb,degC,degC|input,rel_hum,1,1|output,vap_pres,Pa,Pa
ricemath-psychro,vap_pres_from_t_dew_point,ip|input,t_dew_point,degF,degF|output,vap_pres,psi,psi
ricemath-psychro,vap_pres_from_t_dew_point,si|input,t_dew_point,degC,degC|output,vap_pres,Pa,Pa
ricemath-psychro,vapor_pressure_deficit,ip|input,t_dry_bulb,degF,degF|input,hum_ratio,lb/lb,lb/lb|input,pressure,psi,psi|output,vapor_pressure_deficit,psi,psi
ricemath-psychro,vapor_pressure_deficit,si|input,t_dry_bulb,degC,degC|input,hum_ratio,kg/kg,kg/kg|input,pressure,Pa,Pa|output,vapor_pressure_deficit,Pa,Pa
`
