import Foundation
import RiceMathUnitsGlue
import XCTest

final class ErrorTests: XCTestCase {
    func testDimensionMismatchHasKindAndFields() throws {
        XCTAssertThrowsError(try UnitsGlue.convertText(1.0, from: "m", to: "kg")) { error in
            guard let error = error as? UnitsGlueError else { return XCTFail("Wrong error type \(error)") }
            XCTAssertEqual(error.kind, .dimensionMismatch)
            XCTAssertEqual(error.kind.rawValue, error.code & 255)
            XCTAssertNotEqual(error.code, error.code & 255, "The code must name the argument")
        }
    }

    func testUnknownUnitAndSyntax() {
        XCTAssertThrowsError(try UnitsGlue.parseUnit("no_such_unit")) {
            XCTAssertEqual(($0 as? UnitsGlueError)?.kind, .unknownUnit)
        }
        XCTAssertThrowsError(try UnitsGlue.parseUnit("m//s")) {
            XCTAssertEqual(($0 as? UnitsGlueError)?.kind, .syntax)
        }
        XCTAssertThrowsError(try UnitsGlue.findUnitF32("")) { XCTAssertNotNil($0 as? UnitsGlueError) }
    }

    func testBadArgumentsAreErrorsNotCrashes() throws {
        XCTAssertThrowsError(try UnitsGlue.formatBase([1, 2, 3])) {
            XCTAssertEqual(($0 as? UnitsGlueError)?.kind, .invalidInput)
            XCTAssertEqual(($0 as? UnitsGlueError)?.field, "d")
        }
        XCTAssertThrowsError(try UnitsGlue.formatBase([1, 0, 0, 0, 0, 0, 0], capacity: 0)) {
            XCTAssertNotNil($0 as? UnitsGlueError)
        }
        let m = try UnitsGlue.findUnit("m")
        XCTAssertThrowsError(try UnitsGlue.root(m, 0)) { XCTAssertNotNil($0 as? UnitsGlueError) }
        XCTAssertEqual(try UnitsGlue.convertText(1000.0, from: "m", to: "km"), 1.0, accuracy: 1e-9, "The process works after errors")
    }

    func testKindNamesAndOffsets() {
        XCTAssertEqual(UnitsGlue.errorKind(0), .ok)
        XCTAssertEqual(UnitsGlue.errorKind(3 + 256 * 2), .unknownUnit)
        XCTAssertEqual(UnitsGlue.errorKind(200), .unknownError)
        XCTAssertEqual(UnitsGlue.errorKindName(2), "syntax")
    }
}
