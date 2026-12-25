import CRiceMathUnitsGlue

/// A whole number of 128 bits, as two 64-bit parts.
public struct I128: Sendable, Equatable, CustomStringConvertible {
    public var lo: UInt64
    public var hi: Int64

    public init(lo: UInt64, hi: Int64) {
        self.lo = lo
        self.hi = hi
    }

    public init(_ value: Int64) {
        self.init(lo: UInt64(bitPattern: value), hi: value < 0 ? -1 : 0)
    }

    /// The decimal text of the number.
    public var description: String {
        String((Int128(hi) << 64) | Int128(lo))
    }
}

/// An exact fraction.
public struct Rational: Sendable, Equatable, CustomStringConvertible {
    public var num: I128
    public var den: I128

    public init(num: I128, den: I128) {
        self.num = num
        self.den = den
    }

    /// The fraction `value / 1`.
    public init(_ value: Int64) {
        self.init(num: I128(value), den: I128(1))
    }

    /// The text `num/den`.
    public var description: String { "\(num)/\(den)" }
}

/// A conversion map `(v - zero) * ratio * pi^pi`.
public struct Conversion: Sendable, Equatable {
    public var ratio: Rational
    public var pi: Int32
    public var zero: Rational

    public init(ratio: Rational, pi: Int32, zero: Rational) {
        self.ratio = ratio
        self.pi = pi
        self.zero = zero
    }
}

/// A prefix of the table.
public struct Prefix: Sendable, Equatable {
    public var symbol: String
    public var name: String
    public var exponent: Int32

    public init(symbol: String, name: String, exponent: Int32) {
        self.symbol = symbol
        self.name = name
        self.exponent = exponent
    }
}

/// A unit with seven base exponents, a power of pi, an exact factor and offset, and a float value.
public struct UnitOf<Value: Sendable & Equatable>: Sendable, Equatable {
    public var exponents: [Int32]
    public var pi: Int32
    public var factor: Rational
    public var offset: Rational
    public var value: Value

    public init(exponents: [Int32], pi: Int32, factor: Rational, offset: Rational, value: Value) {
        self.exponents = exponents
        self.pi = pi
        self.factor = factor
        self.offset = offset
        self.value = value
    }
}

/// A unit with a `Double` value.
public typealias Unit = UnitOf<Double>
/// A unit with a `Float` value.
public typealias UnitF32 = UnitOf<Float>

/// An argument row of the signature table. `role` is 0 for an input and 1 for an output.
public struct ArgumentOf<Value: Sendable & Equatable>: Sendable, Equatable {
    public var krate: String
    public var function: String
    public var variant: String
    public var name: String
    public var stated: String
    public var expression: String
    public var role: Int32
    public var unit: UnitOf<Value>

    public init(
        krate: String, function: String, variant: String, name: String, stated: String, expression: String,
        role: Int32, unit: UnitOf<Value>
    ) {
        self.krate = krate
        self.function = function
        self.variant = variant
        self.name = name
        self.stated = stated
        self.expression = expression
        self.role = role
        self.unit = unit
    }
}

/// An argument row with a `Double` unit.
public typealias Argument = ArgumentOf<Double>
/// An argument row with a `Float` unit.
public typealias ArgumentF32 = ArgumentOf<Float>

/// The kind of an error of the C library.
public enum ErrorKind: Int32, Sendable, Equatable {
    case ok = 0
    case invalidInput = 1
    case syntax = 2
    case unknownUnit = 3
    case prefixNotAllowed = 4
    case affineInCompound = 5
    case dimensionMismatch = 6
    case noValue = 7
    case nullPointer = 8
    case panic = 9
    case unknownError = 10
}

/// A rejected input. The process stays usable.
public struct UnitsGlueError: Error, Sendable, Equatable, CustomStringConvertible {
    public var kind: ErrorKind
    /// The code of the C function: the kind, plus 256 times (position + 1) of the failed argument.
    public var code: Int32
    /// The bits of the number fields that are set: 1 `expected`, 2 `found`, 4 `index`, 8 `expectedValue`, 16 `foundValue`.
    public var set: UInt32
    public var expected: UInt64
    public var found: UInt64
    public var index: UInt64
    public var expectedValue: Double
    public var foundValue: Double
    /// The name of the C parameter that failed; empty when the kind is all that is known.
    public var field: String
    public var reason: String

    public var description: String {
        "UnitsGlueError(\(kind), field: \(field), reason: \(reason))"
    }
}
