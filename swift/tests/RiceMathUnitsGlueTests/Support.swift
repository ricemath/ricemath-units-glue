import Foundation
import RiceMathUnitsGlue
import XCTest

/// The root folder of the repository: this file is in swift/tests/RiceMathUnitsGlueTests.
let repoRoot: URL = URL(fileURLWithPath: #filePath)
    .deletingLastPathComponent().deletingLastPathComponent().deletingLastPathComponent().deletingLastPathComponent()

/// The names of the C functions in the header, without the prefix. A header with none is a failure.
func headerFunctions() throws -> [String] {
    let url = repoRoot.appendingPathComponent("capi/include/ricemath_unitsglue.h")
    let text = try String(contentsOf: url, encoding: .utf8)
    let expression = try NSRegularExpression(pattern: "\\brm_unitsglue_([a-z0-9_]+)\\(")
    let range = NSRange(text.startIndex..., in: text)
    var names = Set<String>()
    for match in expression.matches(in: text, range: range) {
        if let part = Range(match.range(at: 1), in: text) { names.insert(String(text[part])) }
    }
    XCTAssertFalse(names.isEmpty, "No function found in the C header")
    return names.sorted()
}

/// The replay data: the variable RICEMATH_REPLAY_DATA, or the file that the gate writes for the Java tests.
func replayRows() throws -> (rows: [[String]], end: Int) {
    let path = ProcessInfo.processInfo.environment["RICEMATH_REPLAY_DATA"]
        ?? repoRoot.appendingPathComponent("target/java/fixture_results.tsv").path
    let text = try String(contentsOfFile: path, encoding: .utf8)
    var rows: [[String]] = []
    var end = -1
    for line in text.split(separator: "\n", omittingEmptySubsequences: false) {
        if line.hasPrefix("END ") { end = Int(line.dropFirst(4)) ?? -1 }
        if line.hasPrefix("R\t") { rows.append(line.split(separator: "\t", omittingEmptySubsequences: false).map(String.init)) }
    }
    return (rows, end)
}

/// One hexadecimal column of the replay data: each word holds the bits of a double.
final class Decoder {
    private var data: [Double] = []
    private var position = 0

    init(_ hex: String) {
        if hex != "-" {
            data = hex.split(separator: ",").map { Double(bitPattern: UInt64($0, radix: 16) ?? 0) }
        }
    }

    func next() -> Double {
        defer { position += 1 }
        return data[position]
    }

    func int() -> Int32 { Int32(next()) }

    private func big() -> I128 {
        var value: UInt128 = 0
        for index in 0..<4 { value |= UInt128(Int64(next())) << UInt128(32 * index) }
        return I128(lo: UInt64(truncatingIfNeeded: value), hi: Int64(truncatingIfNeeded: value >> 64))
    }

    func rational() -> Rational { Rational(num: big(), den: big()) }

    func unit<V>(_ cast: (Double) -> V) -> UnitOf<V> {
        let exponents = (0..<7).map { _ in int() }
        return UnitOf(exponents: exponents, pi: int(), factor: rational(), offset: rational(), value: cast(next()))
    }

    func text(prefixed: Bool) -> String {
        let count = prefixed ? Int(int()) : data.count - position
        return String(decoding: (0..<count).map { _ in UInt8(next()) }, as: UTF8.self)
    }

    func argument<V>(_ cast: (Double) -> V) -> ArgumentOf<V> {
        let role = int()
        let unit = unit(cast)
        return ArgumentOf(
            krate: text(prefixed: true), function: text(prefixed: true), variant: text(prefixed: true),
            name: text(prefixed: true), stated: text(prefixed: true), expression: text(prefixed: true),
            role: role, unit: unit)
    }

    func finished() -> Bool { position == data.count }
}

/// The crate, function and variant of the first successful `arguments` row of the replay data.
func signatureRow() throws -> (krate: String, function: String, variant: String) {
    for columns in try replayRows().rows where columns[2] == "14" && columns[6] == "0" {
        let decoder = Decoder(columns[4])
        return (decoder.text(prefixed: true), decoder.text(prefixed: true), decoder.text(prefixed: false))
    }
    XCTFail("No successful arguments row in the replay data")
    return ("", "", "")
}
