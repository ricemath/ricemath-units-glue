import Foundation
import RiceMathUnitsGlue
import XCTest

/// Each C function of the header needs a Swift call here, or a line in docs/language-coverage.md with a reason.
final class CoverageTests: XCTestCase {
    private func near(_ a: Double, _ b: Double) -> Bool { abs(a - b) <= 1e-6 * max(1, abs(b)) }

    /// One call for each C function, keyed by the C name; each closure returns true when the result is right.
    private func calls() throws -> [String: () throws -> Bool] {
        let m = try UnitsGlue.findUnit("m"), ft = try UnitsGlue.findUnit("ft"), s = try UnitsGlue.findUnit("s")
        let mF = try UnitsGlue.findUnitF32("m"), ftF = try UnitsGlue.findUnitF32("ft"), sF = try UnitsGlue.findUnitF32("s")
        let speed: [Int32] = [0, 1, -1, 0, 0, 0, 0]
        let signature = try signatureRow()
        let (krate, function, variant) = signature
        let rows = try UnitsGlue.arguments(krate: krate, function: function, variant: variant)
        let rowsF = try UnitsGlue.argumentsF32(krate: krate, function: function, variant: variant)
        let first = rows.first?.name ?? ""
        return [
            "rm_unitsglue_product": { try UnitsGlue.product(try UnitsGlue.quotient(m, s), s).exponents == m.exponents },
            "rm_unitsglue_product_f32": { try UnitsGlue.product(mF, sF).exponents == [0, 1, 1, 0, 0, 0, 0] },
            "rm_unitsglue_quotient": { try UnitsGlue.quotient(m, s).exponents == speed },
            "rm_unitsglue_quotient_f32": { try UnitsGlue.quotient(mF, sF).exponents == speed },
            "rm_unitsglue_power": { try UnitsGlue.power(m, 2).exponents[1] == 2 },
            "rm_unitsglue_power_f32": { try UnitsGlue.power(mF, 3).exponents[1] == 3 },
            "rm_unitsglue_root": { try UnitsGlue.root(try UnitsGlue.power(m, 2), 2).exponents == m.exponents },
            "rm_unitsglue_root_f32": { try UnitsGlue.root(try UnitsGlue.power(mF, 2), 2).exponents == mF.exponents },
            "rm_unitsglue_factor_value": { self.near(try UnitsGlue.factorValue(ft) / UnitsGlue.factorValue(m), 0.3048) },
            "rm_unitsglue_factor_value_f32": { self.near(Double(try UnitsGlue.factorValue(ftF)), try UnitsGlue.factorValue(ft)) },
            "rm_unitsglue_conversion": { try UnitsGlue.conversion(from: ft, to: m).pi == 0 },
            "rm_unitsglue_conversion_f32": { try UnitsGlue.conversion(from: ftF, to: mF).pi == 0 },
            "rm_unitsglue_convert": { self.near(try UnitsGlue.convert(3.0, from: ft, to: m), 3 * 0.3048) },
            "rm_unitsglue_convert_f32": { self.near(Double(try UnitsGlue.convert(Float(3), from: ftF, to: mF)), 3 * 0.3048) },
            "rm_unitsglue_convert_exact": { try UnitsGlue.convertExact(Rational(1), from: ft, to: m).description == "381/1250" },
            "rm_unitsglue_convert_exact_f32": { try UnitsGlue.convertExact(Rational(1), from: ftF, to: mF).description == "381/1250" },
            "rm_unitsglue_format_base": { try UnitsGlue.formatBase([1, -1, -2, 0, 0, 0, 0]) == "kg*m^-1*s^-2" },
            "rm_unitsglue_format_base_f32": { try UnitsGlue.formatBaseF32([0, 0, 0, 0, 0, 0, 0]) == "1" },
            "rm_unitsglue_symbol_of": { try UnitsGlue.symbolOf(m) == "m" },
            "rm_unitsglue_symbol_of_f32": { try UnitsGlue.symbolOf(mF) == "m" },
            "rm_unitsglue_find_unit": { m.exponents == [0, 1, 0, 0, 0, 0, 0] },
            "rm_unitsglue_find_unit_f32": { mF.exponents == m.exponents },
            "rm_unitsglue_find_prefix": { try UnitsGlue.findPrefix("k").exponent == 3 },
            "rm_unitsglue_find_prefix_f32": { try UnitsGlue.findPrefixF32("m").exponent == -3 },
            "rm_unitsglue_parse_unit": { try UnitsGlue.parseUnit("m/s").exponents == speed },
            "rm_unitsglue_parse_unit_f32": { try UnitsGlue.parseUnitF32("m/s").exponents == speed },
            "rm_unitsglue_convert_text": { self.near(try UnitsGlue.convertText(1000.0, from: "m", to: "km"), 1) },
            "rm_unitsglue_convert_text_f32": { self.near(Double(try UnitsGlue.convertText(Float(1000), from: "m", to: "km")), 1) },
            "rm_unitsglue_arguments": { !rows.isEmpty },
            "rm_unitsglue_arguments_f32": { rowsF.count == rows.count },
            "rm_unitsglue_find_argument": {
                try UnitsGlue.findArgument(krate: krate, function: function, variant: variant, name: first).name == first
            },
            "rm_unitsglue_find_argument_f32": {
                try UnitsGlue.findArgumentF32(krate: krate, function: function, variant: variant, name: first).name == first
            },
            // An affine unit is refused as its own input, so take the rows that accept it.
            "rm_unitsglue_check_argument": { rows.contains { (try? UnitsGlue.checkArgument($0, unit: $0.unit)) != nil } },
            "rm_unitsglue_check_argument_f32": { rowsF.contains { (try? UnitsGlue.checkArgument($0, unit: $0.unit)) != nil } },
            "rm_unitsglue_error_kind": { UnitsGlue.errorKind(6) == .dimensionMismatch },
            "rm_unitsglue_error_kind_name": { UnitsGlue.errorKindName(6) == "dimension_mismatch" },
            "rm_unitsglue_version": { !UnitsGlue.version().isEmpty },
        ]
    }

    /// The names that the table of docs/language-coverage.md lists for Swift with a reason.
    private func tableReasons() throws -> Set<String> {
        let url = repoRoot.appendingPathComponent("docs/language-coverage.md")
        let text = try String(contentsOf: url, encoding: .utf8)
        var names = Set<String>()
        for line in text.split(separator: "\n") {
            let cells = line.split(separator: "|", omittingEmptySubsequences: false)
                .map { $0.trimmingCharacters(in: CharacterSet(charactersIn: " \t`")) }
            if cells.count >= 4, cells[1] == "Swift", cells[2].hasPrefix("rm_unitsglue_"), !cells[3].isEmpty { names.insert(cells[2]) }
        }
        return names
    }

    func testEveryHeaderFunctionHasACallOrAReason() throws {
        let names = try headerFunctions()
        XCTAssertFalse(names.isEmpty)
        let table = try calls()
        let reasons = try tableReasons()
        var called = 0
        for name in names {
            let full = "rm_unitsglue_" + name
            if let call = table[full] {
                XCTAssertTrue(try call(), "Wrong result of \(full)")
                called += 1
            } else {
                XCTAssertTrue(reasons.contains(full), "No Swift call and no reason for \(full)")
            }
        }
        for key in table.keys {
            XCTAssertTrue(names.contains(String(key.dropFirst("rm_unitsglue_".count))), "\(key) is not in the header")
        }
        print("Swift coverage: \(names.count) functions, \(called) with a Swift call")
    }
}
