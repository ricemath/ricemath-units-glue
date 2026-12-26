import Foundation
import RiceMathUnitsGlue

func show(_ label: String, _ value: Double) {
    print("\(label): \(String(format: "%.4f", value))")
}

do {
    show("3 ft in m", try UnitsGlue.convertText(3.0, from: "ft", to: "m"))
    show("32 degF in degC", try UnitsGlue.convertText(32.0, from: "degF", to: "degC"))
    _ = try UnitsGlue.convertText(1.0, from: "m", to: "kg")
} catch let error as UnitsGlueError {
    print("Error: \(error.kind)")
}
