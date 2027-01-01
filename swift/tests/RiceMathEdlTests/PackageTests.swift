import Dispatch
import Foundation
import XCTest
@testable import RiceMathEdl

let repository = URL(fileURLWithPath: #filePath).deletingLastPathComponent()
    .deletingLastPathComponent().deletingLastPathComponent().deletingLastPathComponent()

func uncoveredSymbols(header: String? = nil, wrappers: String? = nil) throws -> [String] {
    let header = try header ?? String(contentsOf: repository.appendingPathComponent(
        "capi/include/ricemath_edl.h"), encoding: .utf8)
    let expression = try NSRegularExpression(pattern: #"\b(rm_edl_\w+)\s*\([^;]*\);"#)
    let matches = expression.matches(in: header, range: NSRange(header.startIndex..., in: header))
    let symbols = matches.compactMap { Range($0.range(at: 1), in: header).map { String(header[$0]) } }
    XCTAssertFalse(symbols.isEmpty, "C header contains no functions")
    let folder = repository.appendingPathComponent("swift/Sources/RiceMathEdl")
    let source: String
    if let wrappers { source = wrappers } else {
        source = try FileManager.default.contentsOfDirectory(at: folder, includingPropertiesForKeys: nil)
            .filter { $0.pathExtension == "swift" }
            .map { try String(contentsOf: $0, encoding: .utf8) }.joined(separator: "\n")
    }
    let excludedText = try String(contentsOf: repository.appendingPathComponent(
        "swift/not-in-this-package.tsv"), encoding: .utf8)
    let excluded = try excludedText.split(separator: "\n").filter { !$0.hasPrefix("#") }.map {
        let fields = $0.split(separator: "\t", omittingEmptySubsequences: false)
        guard fields.count == 2, !fields[1].trimmingCharacters(in: .whitespaces).isEmpty else {
            throw CocoaError(.fileReadCorruptFile)
        }
        return String(fields[0])
    }
    return try symbols.filter { symbol in
        let call = try NSRegularExpression(pattern: "\\b" + symbol + "\\s*\\(")
        return call.firstMatch(in: source, range: NSRange(source.startIndex..., in: source)) == nil
            && !excluded.contains(symbol)
    }
}

final class PackageTests: XCTestCase {
    func testGateWithoutSwift() throws {
        let process = Process()
        process.executableURL = URL(fileURLWithPath: "/bin/bash")
        process.arguments = [repository.appendingPathComponent("swift/gate.sh").path]
        process.environment = ["PATH": ""]
        let output = Pipe()
        process.standardOutput = output
        process.standardError = output
        try process.run()
        let data = output.fileHandleForReading.readDataToEndOfFile()
        process.waitUntilExit()
        XCTAssertEqual(process.terminationStatus, 1)
        let message = String(decoding: data, as: UTF8.self)
        XCTAssertEqual(message, "MISSING TOOL: swift\n")
        XCTAssertFalse(message.contains("SKIPPED"))
    }

    func testHeaderCoverage() throws {
        let missing = try uncoveredSymbols()
        XCTAssertTrue(missing.isEmpty, "Missing Swift calls: \(missing.joined(separator: ", "))")
    }

    func testCoverageNamesMissingFunction() throws {
        let symbol = "rm_edl_future_bulk"
        let missing = try uncoveredSymbols(header: "int32_t \(symbol)(void);", wrappers: "")
        XCTAssertEqual(missing, [symbol])
    }

    func testReplay() throws {
        let files = try FileManager.default.contentsOfDirectory(
            at: repository.appendingPathComponent("tests/data"), includingPropertiesForKeys: nil)
            .filter { $0.pathExtension == "tsv" }.sorted { $0.path < $1.path }
        XCTAssertFalse(files.isEmpty)
        var compared = Set<String>()
        var count = 0
        let aliases: [String: (String, String?, Int)] = [
            "convective_mars": ("convective_heat_flux", "sutton_graves_mars", 0),
            "convective_air": ("convective_heat_flux", "tr_r376_air", 0),
            "convective_enthalpy_air": ("convective_heat_flux_enthalpy", "tr_r376_air", 0),
            "plasma_refractive_index_re": ("plasma_refractive_index", nil, 0),
            "plasma_refractive_index_im": ("plasma_refractive_index", nil, 1)
        ]
        for file in files {
            for line in try String(contentsOf: file, encoding: .utf8).split(separator: "\n") {
                let fields = line.split(separator: "\t", omittingEmptySubsequences: false)
                if line.hasPrefix("#") || fields.count < 3 || fields[0].hasPrefix("setting_")
                    || fields[0].hasPrefix("check_") || fields[0] == "drift_cov" { continue }
                let row = String(fields[0])
                let (name, calibration, part) = aliases[row] ?? (row, nil, 0)
                if !replayNames.contains(name) { continue }
                let values = try fields[1].split(separator: ",").map { value in
                    try XCTUnwrap(Double(value), "invalid fixture input: \(value)")
                }
                let expected = try XCTUnwrap(Double(fields[2]))
                let (plain, uncertain) = try replayCall(name, values, calibration)
                XCTAssertEqual(plain[part], expected, accuracy: abs(expected) * 1e-12 + 1e-300,
                               "\(file.lastPathComponent): \(row): \(fields[1])")
                XCTAssertEqual(plain[part].bitPattern, uncertain[part].bitPattern,
                               "exact uncertain value: \(row)")
                let floatInputs = values.map(Float.init)
                let floatResult = try replayFloatCall(name, floatInputs, calibration)
                let rounded = try replayCall(name, floatInputs.map(Double.init), calibration).0
                XCTAssertEqual(floatResult[part].bitPattern, Float(rounded[part]).bitPattern,
                               "Float overload conversion: \(row)")
                compared.insert(name)
                count += 1
            }
        }
        XCTAssertGreaterThan(count, 30)
        let header = try String(contentsOf: repository.appendingPathComponent(
            "capi/include/ricemath_edl.h"), encoding: .utf8)
        let calls = try NSRegularExpression(pattern: #"\b(rm_edl_\w+)\("#)
        for match in calls.matches(in: header, range: NSRange(header.startIndex..., in: header)) {
            let range = try XCTUnwrap(Range(match.range(at: 1), in: header))
            let symbol = String(header[range])
            let root = symbol.replacingOccurrences(of: #"^rm_edl_(entry|heating|plasma|parachute)_"#,
                                                   with: "", options: .regularExpression)
                .replacingOccurrences(of: #"_(with|u|propagate|batch)$"#, with: "",
                                      options: .regularExpression)
            if !compared.contains(root) {
                print("NO REPLAY: \(symbol): no matching row in the Java replay data")
            }
        }
        print("Replay compared \(count) rows at the Java tolerance; fixtures have no Float reference columns")
    }

    func testErrorsAndSettings() throws {
        XCTAssertThrowsError(try Edl.plasmaFrequency(Double.nan)) {
            XCTAssertEqual(($0 as? EdlError)?.kind, .outOfRange)
            XCTAssertEqual(($0 as? EdlError)?.argument, "electron_density")
        }
        XCTAssertThrowsError(try Edl.canopyDiameterU([Measured(40, -1), Measured(0.8)])) {
            XCTAssertEqual(($0 as? EdlError)?.kind, .badStdDev)
        }
        XCTAssertThrowsError(try Edl.canopyDiameterU([]))
        XCTAssertThrowsError(try Edl.canopyDiameterPropagate([40, 0.8], [1, 0], correlation: []))
        let settings = try Settings()
        let original = try settings.fingerprint()
        let before = try settings.yaml()
        XCTAssertThrowsError(try settings.applyYaml("edl:\n  no_such_key: 1\n")) {
            XCTAssertEqual(($0 as? EdlError)?.kind, .unknownKey)
            XCTAssertGreaterThan(($0 as? EdlError)?.line ?? 0, 0)
        }
        XCTAssertEqual(try settings.yaml(), before)
        try settings.setFraction("vacuum_permittivity", 1, 1_000_000_000_000)
        XCTAssertNotEqual(try settings.fingerprint(), original)
        let copy = try Settings()
        try copy.applyYaml(settings.yaml())
        XCTAssertEqual(try copy.fingerprint(), try settings.fingerprint())
        try copy.validate()
        XCTAssertFalse(try Settings.info().isEmpty)
    }

    func testFourThreads() throws {
        // Each worker owns its settings; no mutable object is shared between threads.
        let group = DispatchGroup()
        let workers = (0..<4).map { _ in
            group.enter()
            return Thread {
                defer { group.leave() }
                do {
                let settings = try Settings()
                let expected = try Edl.debyeLengthWith(settings, 6000, 1e18)
                for _ in 0..<100 {
                    let value = try Edl.debyeLengthWith(settings, 6000, 1e18)
                    XCTAssertEqual(value.bitPattern, expected.bitPattern)
                    XCTAssertGreaterThan(try Edl.canopyDiameterU([Measured(40, 1), Measured(0.8)]).value, 0)
                }
                } catch { XCTFail("thread call failed: \(error)") }
            }
        }
        for worker in workers { worker.start() }
        XCTAssertEqual(group.wait(timeout: .now() + 5), .success)
    }

    func testStructuredCalls() throws {
        let limits = DeploymentLimits(machMin: 0, machMax: 2,
                                      dynamicPressureMinPa: 0, dynamicPressureMaxPa: 1000)
        XCTAssertTrue(try Edl.withinDeploymentLimits(Double(1), Double(100), limits).all)
        XCTAssertTrue(try Edl.withinDeploymentLimits(Float(1), Float(100), limits).all)
        let heights: [Double] = [100, 200]
        let rates: [Double] = [10, 20]
        let winds: [Double] = [1, 2]
        let drift = try Edl.windDrift(heights, rates, winds, winds)
        XCTAssertEqual(drift.eastM, drift.northM)
        XCTAssertEqual(try Edl.windDrift(heights.map(Float.init), rates.map(Float.init),
                                        winds.map(Float.init), winds.map(Float.init)).timeS, drift.timeS)
        XCTAssertThrowsError(try Edl.windDrift(heights, rates, [], winds))
        XCTAssertThrowsError(try Edl.landingEllipse([Double](), Double(1)))
        let covariance: [Double] = [4, 0, 0, 4]
        let ellipse = try Edl.landingEllipse(covariance, Double(1))
        XCTAssertEqual(ellipse.majorM, ellipse.minorM)
        XCTAssertEqual(try Edl.landingEllipse(covariance.map(Float.init), Float(1)).majorM, ellipse.majorM)
        let key = ["tr_r376_air"]
        let single = try Edl.mixtureCoefficient(key, [Double(1)])
        XCTAssertEqual(try Edl.mixtureCoefficient(key, [Float(1)]), single)
        XCTAssertThrowsError(try Edl.mixtureCoefficient(key, [Double]()))
        XCTAssertThrowsError(try Edl.mixtureCoefficient(["not_a_set"], [Double(1)]))
        XCTAssertEqual(try Edl.isBlackedOut(Double(1e18), Double(1e9)),
                       try Edl.isBlackedOut(Float(1e18), Float(1e9)))
        let settings = try Settings()
        XCTAssertFalse(try settings.applyEnvVar("OTHER", "1"))
        XCTAssertTrue(try settings.applyEnvVar("RICEMATH_EDL_STANDARD_GRAVITY", "10"))
        XCTAssertEqual(try settings.get("standard_gravity").value, Double(10))
        try settings.applyEnvText("RICEMATH_EDL_STANDARD_GRAVITY=9\n")
        try settings.set("standard_gravity", Measured(10))
        try settings.setNamed("constants", "codata2022_iau2015")
        XCTAssertThrowsError(try settings.setNamed("constants", "no_such_set"))
    }

    func testBatchAndFloat() throws {
        let inputs: [Double] = [40, 80]
        let coefficients: [Double] = [0.8, 0.9]
        let double = try Edl.canopyDiameterBatch(inputs, coefficients)
        let float = try Edl.canopyDiameterBatch(inputs.map(Float.init), coefficients.map(Float.init))
        for i in inputs.indices {
            XCTAssertEqual(double[i], try Edl.canopyDiameter(inputs[i], coefficients[i]))
            XCTAssertEqual(float[i], try Edl.canopyDiameter(Float(inputs[i]), Float(coefficients[i])))
        }
        let empty: [Double] = []
        XCTAssertTrue(try Edl.canopyDiameterBatch(empty, empty).isEmpty)
        XCTAssertThrowsError(try Edl.canopyDiameterBatch(inputs, []))
        XCTAssertThrowsError(try Edl.canopyDiameterBatch(inputs, [0.8, -1])) {
            XCTAssertEqual(($0 as? EdlError)?.index, 1)
        }
        let result = try Edl.canopyDiameterPropagate(inputs, [0, 0])
        XCTAssertEqual(result.gradient.count, inputs.count)
        XCTAssertEqual(result.value.stdDev, 0)
    }
}
