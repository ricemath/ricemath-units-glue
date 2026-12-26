import CRiceMathUnitsGlue

typealias CDetail = RmUnitsglueErrorDetail

private func text<T>(_ chars: T) -> String {
    withUnsafeBytes(of: chars) { String(decoding: $0.prefix { $0 != 0 }, as: UTF8.self) }
}

func cText(_ value: RmUnitsglueText) -> String {
    guard let pointer = value.ptr else { return "" }
    return String(decoding: UnsafeBufferPointer(start: pointer, count: value.len), as: UTF8.self)
}

extension UnitsGlueError {
    init(code: Int32, detail: CDetail) {
        self.init(
            kind: ErrorKind(rawValue: rm_unitsglue_error_kind(code)) ?? .unknownError,
            code: code, set: detail.set, expected: detail.expected, found: detail.found,
            index: detail.index, expectedValue: detail.expected_value, foundValue: detail.found_value,
            field: text(detail.field), reason: text(detail.reason))
    }

    init(invalid field: String, reason: String) {
        self.init(
            kind: .invalidInput, code: ErrorKind.invalidInput.rawValue, set: 0, expected: 0, found: 0,
            index: 0, expectedValue: 0, foundValue: 0, field: field, reason: reason)
    }
}

/// Call a C function with a detail record. Throws when the code is not zero.
func call(_ body: (UnsafeMutablePointer<CDetail>?) -> Int32) throws {
    var detail = CDetail()
    let code = withUnsafeMutablePointer(to: &detail) { body($0) }
    if code != 0 { throw UnitsGlueError(code: code, detail: detail) }
}

/// Run `body` with the UTF-8 bytes of each text.
func withTexts<R>(_ texts: [String], _ body: ([(UnsafePointer<UInt8>?, Int)]) throws -> R) throws -> R {
    var bytes: [(UnsafePointer<UInt8>?, Int)] = []
    func step(_ index: Int) throws -> R {
        if index == texts.count { return try body(bytes) }
        var current = texts[index]
        return try current.withUTF8 { buffer in
            bytes.append((buffer.baseAddress, buffer.count))
            defer { bytes.removeLast() }
            return try step(index + 1)
        }
    }
    return try step(0)
}

func cI(_ value: I128) -> RmUnitsglueI128 { RmUnitsglueI128(lo: value.lo, hi: value.hi) }
func swiftI(_ value: RmUnitsglueI128) -> I128 { I128(lo: value.lo, hi: value.hi) }
func cRational(_ value: Rational) -> RmUnitsglueRational { RmUnitsglueRational(num: cI(value.num), den: cI(value.den)) }
func swiftRational(_ value: RmUnitsglueRational) -> Rational { Rational(num: swiftI(value.num), den: swiftI(value.den)) }
func swiftConversion(_ value: RmUnitsglueConversion) -> Conversion {
    Conversion(ratio: swiftRational(value.ratio), pi: value.pi, zero: swiftRational(value.zero))
}

func readExponents<T>(_ tuple: T) -> [Int32] {
    withUnsafeBytes(of: tuple) { Array($0.bindMemory(to: Int32.self)) }
}

func writeExponents<T>(_ tuple: inout T, _ values: [Int32]) {
    withUnsafeMutableBytes(of: &tuple) { buffer in
        for index in 0..<(buffer.count / 4) {
            buffer.storeBytes(of: index < values.count ? values[index] : 0, toByteOffset: index * 4, as: Int32.self)
        }
    }
}

/// The two float types of the library, with their C structs.
protocol Native: BinaryFloatingPoint, Sendable {
    associatedtype CUnit
    associatedtype CArgument
    static func makeUnit() -> CUnit
    static func cUnit(_ unit: UnitOf<Self>) -> CUnit
    static func unit(_ native: CUnit) -> UnitOf<Self>
    static func makeArgument() -> CArgument
    static func cArgument(_ argument: ArgumentOf<Self>) -> CArgument
    static func argument(_ native: CArgument) -> ArgumentOf<Self>
}

extension Double: Native {
    typealias CUnit = RmUnitsglueUnit
    typealias CArgument = RmUnitsglueArgument
    static func makeUnit() -> RmUnitsglueUnit { RmUnitsglueUnit() }
    static func cUnit(_ unit: Unit) -> RmUnitsglueUnit {
        var c = RmUnitsglueUnit()
        writeExponents(&c.exponents, unit.exponents)
        c.pi = unit.pi
        c.factor_num = cI(unit.factor.num)
        c.factor_den = cI(unit.factor.den)
        c.offset_num = cI(unit.offset.num)
        c.offset_den = cI(unit.offset.den)
        c.value = unit.value
        return c
    }
    static func unit(_ c: RmUnitsglueUnit) -> Unit {
        Unit(
            exponents: readExponents(c.exponents), pi: c.pi,
            factor: Rational(num: swiftI(c.factor_num), den: swiftI(c.factor_den)),
            offset: Rational(num: swiftI(c.offset_num), den: swiftI(c.offset_den)), value: c.value)
    }
    static func makeArgument() -> RmUnitsglueArgument { RmUnitsglueArgument() }
    static func cArgument(_ argument: Argument) -> RmUnitsglueArgument {
        var c = RmUnitsglueArgument()
        c.role = argument.role
        c.unit = cUnit(argument.unit)
        return c
    }
    static func argument(_ c: RmUnitsglueArgument) -> Argument {
        Argument(
            krate: cText(c.krate), function: cText(c.function), variant: cText(c.variant), name: cText(c.name),
            stated: cText(c.stated), expression: cText(c.expression), role: c.role, unit: unit(c.unit))
    }
}

extension Float: Native {
    typealias CUnit = RmUnitsglueUnit_f32
    typealias CArgument = RmUnitsglueArgument_f32
    static func makeUnit() -> RmUnitsglueUnit_f32 { RmUnitsglueUnit_f32() }
    static func cUnit(_ unit: UnitF32) -> RmUnitsglueUnit_f32 {
        var c = RmUnitsglueUnit_f32()
        writeExponents(&c.exponents, unit.exponents)
        c.pi = unit.pi
        c.factor_num = cI(unit.factor.num)
        c.factor_den = cI(unit.factor.den)
        c.offset_num = cI(unit.offset.num)
        c.offset_den = cI(unit.offset.den)
        c.value = unit.value
        return c
    }
    static func unit(_ c: RmUnitsglueUnit_f32) -> UnitF32 {
        UnitF32(
            exponents: readExponents(c.exponents), pi: c.pi,
            factor: Rational(num: swiftI(c.factor_num), den: swiftI(c.factor_den)),
            offset: Rational(num: swiftI(c.offset_num), den: swiftI(c.offset_den)), value: c.value)
    }
    static func makeArgument() -> RmUnitsglueArgument_f32 { RmUnitsglueArgument_f32() }
    static func cArgument(_ argument: ArgumentF32) -> RmUnitsglueArgument_f32 {
        var c = RmUnitsglueArgument_f32()
        c.role = argument.role
        c.unit = cUnit(argument.unit)
        return c
    }
    static func argument(_ c: RmUnitsglueArgument_f32) -> ArgumentF32 {
        ArgumentF32(
            krate: cText(c.krate), function: cText(c.function), variant: cText(c.variant), name: cText(c.name),
            stated: cText(c.stated), expression: cText(c.expression), role: c.role, unit: unit(c.unit))
    }
}
