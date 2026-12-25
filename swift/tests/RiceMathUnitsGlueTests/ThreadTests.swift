import Foundation
import RiceMathUnitsGlue
import XCTest

/// Four threads call the library at the same time, with good and bad inputs.
final class ThreadTests: XCTestCase {
    func testFourThreads() {
        let failures = LockedCounter()
        let finished = LockedCounter()
        let group = DispatchGroup()
        for worker in 0..<4 {
            group.enter()
            Thread.detachNewThread {
                for round in 0..<500 {
                    let value = Double(round + worker)
                    do {
                        let metres = try UnitsGlue.convertText(value, from: "ft", to: "m")
                        if abs(metres - value * 0.3048) > 1e-9 * max(1, value) { failures.add() }
                        _ = try UnitsGlue.convertText(1.0, from: "m", to: "kg")
                        failures.add()
                    } catch let error as UnitsGlueError {
                        if error.kind != .dimensionMismatch { failures.add() }
                    } catch {
                        failures.add()
                    }
                }
                finished.add()
                group.leave()
            }
        }
        XCTAssertEqual(group.wait(timeout: .now() + 50), .success)
        XCTAssertEqual(finished.value, 4)
        XCTAssertEqual(failures.value, 0)
    }
}

final class LockedCounter: @unchecked Sendable {
    private let lock = NSLock()
    private var count = 0
    func add() { lock.lock(); count += 1; lock.unlock() }
    var value: Int { lock.lock(); defer { lock.unlock() }; return count }
}
