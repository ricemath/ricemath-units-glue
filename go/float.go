// Float helpers follow src/float.rs. Abs and conversions give the same bits as
// Rust libm/IEEE operations, including float32. Ldexp uses Go math in float64;
// binary scaling is exact before the final float32 rounding (including subnormals).
// It therefore agrees with libm ldexpf; no transcendental approximation is used.
// Pi powers retain the oracle-generated bits rather than using math.Pow, whose
// algorithm differs from libm and would compute float32 results in float64.

package unitsglue

import "math"

func is32[T Float]() bool { return T(1)+T(0x1p-24) == T(1) }
func epsilon[T Float]() T {
	if is32[T]() {
		return fromF64[T](0x1p-23)
	}
	return fromF64[T](0x1p-52)
}
func fromF64[T Float](v float64) T     { return T(v) }
func toF64[T Float](x T) float64       { return float64(x) }
func fromMantissa[T Float](m uint64) T { return fromF64[T](float64(m)) }
func abs[T Float](x T) T               { return T(math.Abs(float64(x))) }
func ldexp[T Float](x T, e int32) T    { return T(math.Ldexp(float64(x), int(e))) }
func isFinite[T Float](x T) bool       { return !math.IsInf(float64(x), 0) && !math.IsNaN(float64(x)) }

func piPower[T Float](k int32) (T, bool) {
	if k < -8 || k > 8 {
		return 0, false
	}
	if is32[T]() {
		return T(math.Float32frombits(piBits32[k+8])), true
	}
	return T(math.Float64frombits(piBits64[k+8])), true
}

// Mechanically transcribed from the oracle output in src/generated/units.rs.
var piBits64 = [...]uint64{
	0x3f1b_a0a1_2450_c6b4,
	0x3f35_b2d4_873d_06a7,
	0x3f51_0ac0_e0a9_d163,
	0x3f6a_c4ff_3f4b_8c2a,
	0x3f85_0654_d05c_8a40,
	0x3fa0_8345_eb45_d77e,
	0x3fb9_f02f_6222_c720,
	0x3fd4_5f30_6dc9_c883,
	0x3ff0_0000_0000_0000,
	0x4009_21fb_5444_2d18,
	0x4023_bd3c_c9be_45de,
	0x403f_019b_5938_9d7c,
	0x4058_5a2e_8c29_0826,
	0x4073_2050_a0fe_5034,
	0x408e_0b1d_1185_6df8,
	0x40a7_9896_21f3_7f34,
	0x40c2_8843_f855_a862,
}

var piBits32 = [...]uint32{
	0x38dd_0509,
	0x39ad_96a4,
	0x3a88_5607,
	0x3b56_27fa,
	0x3c28_32a7,
	0x3d04_1a2f,
	0x3dcf_817b,
	0x3ea2_f983,
	0x3f80_0000,
	0x4049_0fdb,
	0x411d_e9e6,
	0x41f8_0cdb,
	0x42c2_d174,
	0x4399_0285,
	0x4470_58e9,
	0x453c_c4b1,
	0x4614_4220,
}
