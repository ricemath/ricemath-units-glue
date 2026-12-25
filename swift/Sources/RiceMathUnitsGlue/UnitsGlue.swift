import CRiceMathUnitsGlue

typealias DetailPointer = UnsafeMutablePointer<CDetail>?

// MARK: generic helpers over the two float types

private func unitUnit<V: Native>(
    _ function: (UnsafePointer<V.CUnit>?, UnsafePointer<V.CUnit>?, UnsafeMutablePointer<V.CUnit>?, DetailPointer) -> Int32,
    _ a: UnitOf<V>, _ b: UnitOf<V>
) throws -> UnitOf<V> {
    var out = V.makeUnit()
    try withUnsafePointer(to: V.cUnit(a)) { pa in
        try withUnsafePointer(to: V.cUnit(b)) { pb in try call { function(pa, pb, &out, $0) } }
    }
    return V.unit(out)
}

private func unitInt<V: Native>(
    _ function: (UnsafePointer<V.CUnit>?, Int32, UnsafeMutablePointer<V.CUnit>?, DetailPointer) -> Int32,
    _ a: UnitOf<V>, _ k: Int32
) throws -> UnitOf<V> {
    var out = V.makeUnit()
    try withUnsafePointer(to: V.cUnit(a)) { pa in try call { function(pa, k, &out, $0) } }
    return V.unit(out)
}

private func unitNumber<V: Native>(
    _ function: (UnsafePointer<V.CUnit>?, UnsafeMutablePointer<V>?, DetailPointer) -> Int32,
    _ a: UnitOf<V>
) throws -> V {
    var out: V = 0
    try withUnsafePointer(to: V.cUnit(a)) { pa in try call { function(pa, &out, $0) } }
    return out
}

private func unitsConversion<V: Native>(
    _ function: (UnsafePointer<V.CUnit>?, UnsafePointer<V.CUnit>?, UnsafeMutablePointer<RmUnitsglueConversion>?, DetailPointer) -> Int32,
    _ a: UnitOf<V>, _ b: UnitOf<V>
) throws -> Conversion {
    var out = RmUnitsglueConversion()
    try withUnsafePointer(to: V.cUnit(a)) { pa in
        try withUnsafePointer(to: V.cUnit(b)) { pb in try call { function(pa, pb, &out, $0) } }
    }
    return swiftConversion(out)
}

private func convertNumber<V: Native>(
    _ function: (V, UnsafePointer<V.CUnit>?, UnsafePointer<V.CUnit>?, UnsafeMutablePointer<V>?, DetailPointer) -> Int32,
    _ value: V, _ from: UnitOf<V>, _ to: UnitOf<V>
) throws -> V {
    var out: V = 0
    try withUnsafePointer(to: V.cUnit(from)) { pa in
        try withUnsafePointer(to: V.cUnit(to)) { pb in try call { function(value, pa, pb, &out, $0) } }
    }
    return out
}

private func convertRational<V: Native>(
    _ function: (UnsafePointer<RmUnitsglueRational>?, UnsafePointer<V.CUnit>?, UnsafePointer<V.CUnit>?, UnsafeMutablePointer<RmUnitsglueRational>?, DetailPointer) -> Int32,
    _ value: Rational, _ from: UnitOf<V>, _ to: UnitOf<V>
) throws -> Rational {
    var out = RmUnitsglueRational()
    try withUnsafePointer(to: cRational(value)) { pv in
        try withUnsafePointer(to: V.cUnit(from)) { pa in
            try withUnsafePointer(to: V.cUnit(to)) { pb in try call { function(pv, pa, pb, &out, $0) } }
        }
    }
    return swiftRational(out)
}

private func baseText(
    _ function: (UnsafePointer<(Int32, Int32, Int32, Int32, Int32, Int32, Int32)>?, UnsafeMutablePointer<UInt8>?, Int, UnsafeMutablePointer<Int>?, DetailPointer) -> Int32,
    _ exponents: [Int32], _ capacity: Int
) throws -> String {
    guard exponents.count == 7 else {
        throw UnitsGlueError(invalid: "d", reason: "exponents must have 7 entries")
    }
    let tuple = (exponents[0], exponents[1], exponents[2], exponents[3], exponents[4], exponents[5], exponents[6])
    var buffer = [UInt8](repeating: 0, count: max(capacity, 1))
    var count = 0
    try withUnsafePointer(to: tuple) { pd in
        try buffer.withUnsafeMutableBufferPointer { b in try call { function(pd, b.baseAddress, capacity, &count, $0) } }
    }
    return String(decoding: buffer.prefix(count), as: UTF8.self)
}

private func symbol<V: Native>(
    _ function: (UnsafePointer<V.CUnit>?, UnsafeMutablePointer<RmUnitsglueText>?, DetailPointer) -> Int32,
    _ unit: UnitOf<V>
) throws -> String {
    var out = RmUnitsglueText()
    try withUnsafePointer(to: V.cUnit(unit)) { p in try call { function(p, &out, $0) } }
    return cText(out)
}

private func fromText<V: Native>(
    _ function: (UnsafePointer<UInt8>?, Int, UnsafeMutablePointer<V.CUnit>?, DetailPointer) -> Int32,
    _ text: String
) throws -> UnitOf<V> {
    var out = V.makeUnit()
    try withTexts([text]) { t in try call { function(t[0].0, t[0].1, &out, $0) } }
    return V.unit(out)
}

private func prefixOf(
    _ function: (UnsafePointer<UInt8>?, Int, UnsafeMutablePointer<RmUnitsgluePrefix>?, DetailPointer) -> Int32,
    _ text: String
) throws -> Prefix {
    var out = RmUnitsgluePrefix()
    try withTexts([text]) { t in try call { function(t[0].0, t[0].1, &out, $0) } }
    return Prefix(symbol: cText(out.symbol), name: cText(out.name), exponent: out.exponent)
}

private func textConvert<V: Native>(
    _ function: (V, UnsafePointer<UInt8>?, Int, UnsafePointer<UInt8>?, Int, UnsafeMutablePointer<V>?, DetailPointer) -> Int32,
    _ value: V, _ from: String, _ to: String
) throws -> V {
    var out: V = 0
    try withTexts([from, to]) { t in try call { function(value, t[0].0, t[0].1, t[1].0, t[1].1, &out, $0) } }
    return out
}

private func argumentRows<V: Native>(
    _ function: (UnsafePointer<UInt8>?, Int, UnsafePointer<UInt8>?, Int, UnsafePointer<UInt8>?, Int, UnsafeMutablePointer<V.CArgument>?, Int, UnsafeMutablePointer<Int>?, DetailPointer) -> Int32,
    _ krate: String, _ name: String, _ variant: String, _ capacity: Int
) throws -> [ArgumentOf<V>] {
    var rows = [V.CArgument](repeating: V.makeArgument(), count: max(capacity, 1))
    var count = 0
    try withTexts([krate, name, variant]) { t in
        try rows.withUnsafeMutableBufferPointer { b in
            try call { function(t[0].0, t[0].1, t[1].0, t[1].1, t[2].0, t[2].1, b.baseAddress, capacity, &count, $0) }
        }
    }
    return rows.prefix(count).map { V.argument($0) }
}

private func oneArgument<V: Native>(
    _ function: (UnsafePointer<UInt8>?, Int, UnsafePointer<UInt8>?, Int, UnsafePointer<UInt8>?, Int, UnsafePointer<UInt8>?, Int, UnsafeMutablePointer<V.CArgument>?, DetailPointer) -> Int32,
    _ krate: String, _ name: String, _ variant: String, _ argument: String
) throws -> ArgumentOf<V> {
    var out = V.makeArgument()
    try withTexts([krate, name, variant, argument]) { t in
        try call { function(t[0].0, t[0].1, t[1].0, t[1].1, t[2].0, t[2].1, t[3].0, t[3].1, &out, $0) }
    }
    return V.argument(out)
}

private func checked<V: Native>(
    _ function: (UnsafePointer<V.CArgument>?, UnsafePointer<V.CUnit>?, UnsafeMutablePointer<RmUnitsglueConversion>?, DetailPointer) -> Int32,
    _ argument: ArgumentOf<V>, _ unit: UnitOf<V>
) throws -> Conversion {
    var out = RmUnitsglueConversion()
    try withUnsafePointer(to: V.cArgument(argument)) { pa in
        try withUnsafePointer(to: V.cUnit(unit)) { pu in try call { function(pa, pu, &out, $0) } }
    }
    return swiftConversion(out)
}

/// The functions of the C library. Each function with a float form has a `Double` and a `Float` overload.
/// A rejected input throws ``UnitsGlueError``.
public enum UnitsGlue {
    public static func product(_ a: Unit, _ b: Unit) throws -> Unit { try unitUnit(rm_unitsglue_product, a, b) }
    public static func product(_ a: UnitF32, _ b: UnitF32) throws -> UnitF32 { try unitUnit(rm_unitsglue_product_f32, a, b) }
    public static func quotient(_ a: Unit, _ b: Unit) throws -> Unit { try unitUnit(rm_unitsglue_quotient, a, b) }
    public static func quotient(_ a: UnitF32, _ b: UnitF32) throws -> UnitF32 { try unitUnit(rm_unitsglue_quotient_f32, a, b) }
    public static func power(_ u: Unit, _ k: Int32) throws -> Unit { try unitInt(rm_unitsglue_power, u, k) }
    public static func power(_ u: UnitF32, _ k: Int32) throws -> UnitF32 { try unitInt(rm_unitsglue_power_f32, u, k) }
    public static func root(_ u: Unit, _ n: Int32) throws -> Unit { try unitInt(rm_unitsglue_root, u, n) }
    public static func root(_ u: UnitF32, _ n: Int32) throws -> UnitF32 { try unitInt(rm_unitsglue_root_f32, u, n) }
    public static func factorValue(_ u: Unit) throws -> Double { try unitNumber(rm_unitsglue_factor_value, u) }
    public static func factorValue(_ u: UnitF32) throws -> Float { try unitNumber(rm_unitsglue_factor_value_f32, u) }
    public static func conversion(from: Unit, to: Unit) throws -> Conversion { try unitsConversion(rm_unitsglue_conversion, from, to) }
    public static func conversion(from: UnitF32, to: UnitF32) throws -> Conversion { try unitsConversion(rm_unitsglue_conversion_f32, from, to) }
    public static func convert(_ value: Double, from: Unit, to: Unit) throws -> Double { try convertNumber(rm_unitsglue_convert, value, from, to) }
    public static func convert(_ value: Float, from: UnitF32, to: UnitF32) throws -> Float { try convertNumber(rm_unitsglue_convert_f32, value, from, to) }
    public static func convertExact(_ value: Rational, from: Unit, to: Unit) throws -> Rational {
        try convertRational(rm_unitsglue_convert_exact, value, from, to)
    }
    public static func convertExact(_ value: Rational, from: UnitF32, to: UnitF32) throws -> Rational {
        try convertRational(rm_unitsglue_convert_exact_f32, value, from, to)
    }
    /// The base form of 7 exponents, for example `kg*m^-1*s^-2`. `capacity` is the largest text size in bytes.
    public static func formatBase(_ exponents: [Int32], capacity: Int = 256) throws -> String {
        try baseText(rm_unitsglue_format_base, exponents, capacity)
    }
    public static func formatBaseF32(_ exponents: [Int32], capacity: Int = 256) throws -> String {
        try baseText(rm_unitsglue_format_base_f32, exponents, capacity)
    }
    public static func symbolOf(_ u: Unit) throws -> String { try symbol(rm_unitsglue_symbol_of, u) }
    public static func symbolOf(_ u: UnitF32) throws -> String { try symbol(rm_unitsglue_symbol_of_f32, u) }
    public static func findUnit(_ symbol: String) throws -> Unit { try fromText(rm_unitsglue_find_unit, symbol) }
    public static func findUnitF32(_ symbol: String) throws -> UnitF32 { try fromText(rm_unitsglue_find_unit_f32, symbol) }
    public static func findPrefix(_ symbol: String) throws -> Prefix { try prefixOf(rm_unitsglue_find_prefix, symbol) }
    public static func findPrefixF32(_ symbol: String) throws -> Prefix { try prefixOf(rm_unitsglue_find_prefix_f32, symbol) }
    public static func parseUnit(_ text: String) throws -> Unit { try fromText(rm_unitsglue_parse_unit, text) }
    public static func parseUnitF32(_ text: String) throws -> UnitF32 { try fromText(rm_unitsglue_parse_unit_f32, text) }
    public static func convertText(_ value: Double, from: String, to: String) throws -> Double {
        try textConvert(rm_unitsglue_convert_text, value, from, to)
    }
    public static func convertText(_ value: Float, from: String, to: String) throws -> Float {
        try textConvert(rm_unitsglue_convert_text_f32, value, from, to)
    }
    /// The argument rows of a function of another library. `capacity` is the largest row count.
    public static func arguments(krate: String, function: String, variant: String, capacity: Int = 64) throws -> [Argument] {
        try argumentRows(rm_unitsglue_arguments, krate, function, variant, capacity)
    }
    public static func argumentsF32(krate: String, function: String, variant: String, capacity: Int = 64) throws -> [ArgumentF32] {
        try argumentRows(rm_unitsglue_arguments_f32, krate, function, variant, capacity)
    }
    public static func findArgument(krate: String, function: String, variant: String, name: String) throws -> Argument {
        try oneArgument(rm_unitsglue_find_argument, krate, function, variant, name)
    }
    public static func findArgumentF32(krate: String, function: String, variant: String, name: String) throws -> ArgumentF32 {
        try oneArgument(rm_unitsglue_find_argument_f32, krate, function, variant, name)
    }
    public static func checkArgument(_ argument: Argument, unit: Unit) throws -> Conversion {
        try checked(rm_unitsglue_check_argument, argument, unit)
    }
    public static func checkArgument(_ argument: ArgumentF32, unit: UnitF32) throws -> Conversion {
        try checked(rm_unitsglue_check_argument_f32, argument, unit)
    }
    /// The kind of a code of the C library.
    public static func errorKind(_ code: Int32) -> ErrorKind {
        ErrorKind(rawValue: rm_unitsglue_error_kind(code)) ?? .unknownError
    }
    /// The name of the kind of a code, for example `dimension_mismatch`.
    public static func errorKindName(_ code: Int32) -> String { String(cString: rm_unitsglue_error_kind_name(code)) }
    /// The version of the C library.
    public static func version() -> String { String(cString: rm_unitsglue_version()) }
}
