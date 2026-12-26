import Foundation
import RiceMathUnitsGlue
import XCTest

/// Replays the rows that the Java tests replay, with the same rule: exact results and equal float bits.
final class ReplayTests: XCTestCase {
    private static let inputs = ["uu", "uu", "un", "un", "u", "uu", "vuu", "ruu", "nnnnnnnn", "u", "t", "t", "t", "vlt", "llt", "lllt", "uu"]
    private static let outputs = Array("uuuuvcvrttupuvAac")

    /// Read one codec: the text of the value (a float prints its shortest text, so equal text is equal bits).
    private func show<V: Sendable & Equatable>(_ codec: Character, _ d: Decoder, _ cast: (Double) -> V) -> String {
        switch codec {
        case "n": return String(d.int())
        case "v": return String(describing: cast(d.next()))
        case "u": return String(reflecting: d.unit(cast))
        case "r": return String(reflecting: d.rational())
        case "c": return String(reflecting: Conversion(ratio: d.rational(), pi: d.int(), zero: d.rational()))
        case "t": return d.text(prefixed: false)
        case "a": return String(reflecting: d.argument(cast))
        case "A": return String(reflecting: (0..<d.int()).map { _ in d.argument(cast) })
        case "p":
            let exponent = d.int()
            let symbol = d.text(prefixed: true)
            return String(reflecting: Prefix(symbol: symbol, name: d.text(prefixed: false), exponent: exponent))
        default: XCTFail("Unknown codec \(codec)"); return ""
        }
    }

    private func run64(_ function: Int, _ d: Decoder) throws -> String {
        let cast: (Double) -> Double = { $0 }
        switch function {
        case 0: return String(reflecting: try UnitsGlue.product(d.unit(cast), d.unit(cast)))
        case 1: return String(reflecting: try UnitsGlue.quotient(d.unit(cast), d.unit(cast)))
        case 2: return String(reflecting: try UnitsGlue.power(d.unit(cast), d.int()))
        case 3: return String(reflecting: try UnitsGlue.root(d.unit(cast), d.int()))
        case 4: return String(describing: try UnitsGlue.factorValue(d.unit(cast)))
        case 5: return String(reflecting: try UnitsGlue.conversion(from: d.unit(cast), to: d.unit(cast)))
        case 6: return String(describing: try UnitsGlue.convert(d.next(), from: d.unit(cast), to: d.unit(cast)))
        case 7: return String(reflecting: try UnitsGlue.convertExact(d.rational(), from: d.unit(cast), to: d.unit(cast)))
        case 8:
            let exponents = (0..<7).map { _ in d.int() }
            return try UnitsGlue.formatBase(exponents, capacity: Int(d.int()))
        case 9: return try UnitsGlue.symbolOf(d.unit(cast))
        case 10: return String(reflecting: try UnitsGlue.findUnit(d.text(prefixed: false)))
        case 11: return String(reflecting: try UnitsGlue.findPrefix(d.text(prefixed: false)))
        case 12: return String(reflecting: try UnitsGlue.parseUnit(d.text(prefixed: false)))
        case 13:
            let value = d.next()
            let from = d.text(prefixed: true)
            return String(describing: try UnitsGlue.convertText(value, from: from, to: d.text(prefixed: false)))
        case 14:
            let krate = d.text(prefixed: true), name = d.text(prefixed: true)
            return String(reflecting: try UnitsGlue.arguments(krate: krate, function: name, variant: d.text(prefixed: false)))
        case 15:
            let krate = d.text(prefixed: true), name = d.text(prefixed: true), variant = d.text(prefixed: true)
            return String(reflecting: try UnitsGlue.findArgument(krate: krate, function: name, variant: variant, name: d.text(prefixed: false)))
        default:
            let row = Argument(krate: "", function: "", variant: "", name: "", stated: "", expression: "", role: 0, unit: d.unit(cast))
            return String(reflecting: try UnitsGlue.checkArgument(row, unit: d.unit(cast)))
        }
    }

    private func run32(_ function: Int, _ d: Decoder) throws -> String {
        let cast: (Double) -> Float = { Float($0) }
        switch function {
        case 0: return String(reflecting: try UnitsGlue.product(d.unit(cast), d.unit(cast)))
        case 1: return String(reflecting: try UnitsGlue.quotient(d.unit(cast), d.unit(cast)))
        case 2: return String(reflecting: try UnitsGlue.power(d.unit(cast), d.int()))
        case 3: return String(reflecting: try UnitsGlue.root(d.unit(cast), d.int()))
        case 4: return String(describing: try UnitsGlue.factorValue(d.unit(cast)))
        case 5: return String(reflecting: try UnitsGlue.conversion(from: d.unit(cast), to: d.unit(cast)))
        case 6: return String(describing: try UnitsGlue.convert(Float(d.next()), from: d.unit(cast), to: d.unit(cast)))
        case 7: return String(reflecting: try UnitsGlue.convertExact(d.rational(), from: d.unit(cast), to: d.unit(cast)))
        case 8:
            let exponents = (0..<7).map { _ in d.int() }
            return try UnitsGlue.formatBaseF32(exponents, capacity: Int(d.int()))
        case 9: return try UnitsGlue.symbolOf(d.unit(cast))
        case 10: return String(reflecting: try UnitsGlue.findUnitF32(d.text(prefixed: false)))
        case 11: return String(reflecting: try UnitsGlue.findPrefixF32(d.text(prefixed: false)))
        case 12: return String(reflecting: try UnitsGlue.parseUnitF32(d.text(prefixed: false)))
        case 13:
            let value = Float(d.next())
            let from = d.text(prefixed: true)
            return String(describing: try UnitsGlue.convertText(value, from: from, to: d.text(prefixed: false)))
        case 14:
            let krate = d.text(prefixed: true), name = d.text(prefixed: true)
            return String(reflecting: try UnitsGlue.argumentsF32(krate: krate, function: name, variant: d.text(prefixed: false)))
        case 15:
            let krate = d.text(prefixed: true), name = d.text(prefixed: true), variant = d.text(prefixed: true)
            return String(reflecting: try UnitsGlue.findArgumentF32(krate: krate, function: name, variant: variant, name: d.text(prefixed: false)))
        default:
            let row = ArgumentF32(krate: "", function: "", variant: "", name: "", stated: "", expression: "", role: 0, unit: d.unit(cast))
            return String(reflecting: try UnitsGlue.checkArgument(row, unit: d.unit(cast)))
        }
    }

    /// Run one row. Returns false and records a failure when the row differs.
    private func replay(_ columns: [String]) -> Bool {
        let single = columns[1] == "f32"
        let function = Int(columns[2]) ?? -1
        let code = Int32(columns[6]) ?? -1
        let label = "\(columns[1]) function \(function) case \(columns[3])"
        let input = Decoder(columns[4])
        do {
            let actual = single ? try run32(function, input) : try run64(function, input)
            XCTAssertTrue(input.finished(), "\(label): unconsumed input")
            XCTAssertEqual(code, 0, "\(label): expected C error \(code)")
            let output = Decoder(columns[5])
            let expected = single
                ? show(Self.outputs[function], output, { Float($0) }) : show(Self.outputs[function], output, { $0 })
            XCTAssertTrue(output.finished(), "\(label): unconsumed output")
            XCTAssertEqual(actual, expected, label)
        } catch let error as UnitsGlueError {
            XCTAssertNotEqual(code, 0, "\(label): unexpected error \(error)")
            XCTAssertEqual(error.code, code, label)
            XCTAssertEqual(error.field, columns[7] == "-" ? "" : columns[7], label)
            XCTAssertEqual(error.kind, ErrorKind(rawValue: code & 255), label)
        } catch {
            XCTFail("\(label): \(error)")
        }
        return true
    }

    func testReplayAllRows() throws {
        let start = Date()
        let data = try replayRows()
        var seen = Set<String>()
        for columns in data.rows {
            XCTAssertTrue(replay(columns))
            seen.insert("\(columns[1]):\(columns[2])")
        }
        XCTAssertGreaterThan(data.rows.count, 0, "No replay row")
        XCTAssertEqual(data.rows.count, data.end, "Replay count and END differ")
        for function in 0..<Self.outputs.count {
            XCTAssertTrue(seen.contains("f32:\(function)") || seen.contains("exact:\(function)"), "Missing f32 operation \(function)")
            XCTAssertTrue(seen.contains("f64:\(function)") || seen.contains("exact:\(function)"), "Missing f64 operation \(function)")
        }
        XCTAssertLessThan(Date().timeIntervalSince(start), 60, "Replay exceeded one minute")
        print("Swift replay: \(data.rows.count) rows compared, exact results and equal float bits")
    }
}
