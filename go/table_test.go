package unitsglue

import "testing"

// Given table categories, when formatted, then names are stable and unknown values stay distinct.
func TestKindString(t *testing.T) {
	for _, c := range []struct {
		kind Kind
		want string
	}{
		{KindSiBase, "SiBase"},
		{KindSiDerived, "SiDerived"},
		{KindSiAccepted, "SiAccepted"},
		{KindCustomary, "Customary"},
		{KindTemperature, "Temperature"},
		{Kind(-1), "Kind(-1)"},
		{Kind(5), "Kind(5)"},
	} {
		check(t, c.kind.String() == c.want, c.kind)
	}
}

func TestRoleString(t *testing.T) {
	for _, c := range []struct {
		role Role
		want string
	}{
		{RoleInput, "input"},
		{RoleOutput, "output"},
		{Role(-1), "Role(-1)"},
		{Role(2), "Role(2)"},
	} {
		check(t, c.role.String() == c.want, c.role)
	}
}

// Given synthetic metadata, when stored in table rows, then every field is preserved.
func TestUnitDefPrefixArgument(t *testing.T) {
	u, err := NewUnit(NewDimension(0, 1, 0, 0, 0, 0, 0), rationalTest(t, "2", "3"), 0)
	check(t, err == nil, err)
	def := UnitDef{Symbol: "test", Name: "test length", Kind: KindCustomary, Prefixable: true, Unit: u}
	check(t, def.Symbol == "test" && def.Name == "test length" && def.Kind == KindCustomary && def.Prefixable && def.Unit.Value() == u.Value(), def)
	prefix := Prefix{Symbol: "test", Name: "test prefix", Exponent: -7}
	check(t, prefix.Symbol == "test" && prefix.Name == "test prefix" && prefix.Exponent == -7, prefix)
	a := Argument{Krate: "test", Function: "f", Variant: "si", Role: RoleInput, Name: "x", Stated: "test", Expression: "test^1", Unit: u}
	check(t, a.Krate == "test" && a.Function == "f" && a.Variant == "si" && a.Role == RoleInput && a.Name == "x", a)
	check(t, a.Stated == "test" && a.Expression == "test^1" && a.Unit.Factor().String() == "2/3", a)
}
