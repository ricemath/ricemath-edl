import Foundation
import RiceMathEdl

let frequency = try Edl.plasmaFrequency(Double(1e18))
print(String(format: "plasma frequency: %.4e Hz", frequency))
let diameter = try Edl.canopyDiameterU([Measured(40, 1), Measured(0.8, 0.02)])
print(String(format: "canopy diameter: %.4f m, std dev %.4f m", diameter.value, diameter.stdDev))
do {
    _ = try Edl.plasmaFrequency(Double.nan)
} catch let error as EdlError {
    print("error kind: \(error.kind), argument: \(error.argument)")
}
