import Foundation
import XCTest
@testable import RiceMathEdl

final class PackageTests: XCTestCase {
    func testHeaderCoverage() throws {
        let missing = try uncoveredSymbols()
        XCTAssertTrue(missing.isEmpty, "Missing Swift calls: \(missing.joined(separator: ", "))")
    }
}
