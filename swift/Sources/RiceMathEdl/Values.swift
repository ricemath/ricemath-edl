import CRiceMathEdl

/// A measured input. Use a zero standard deviation for an exact input.
public struct Measured: Sendable, Equatable {
    public var value: Double
    public var stdDev: Double
    public init(_ value: Double, _ stdDev: Double = 0) {
        self.value = value
        self.stdDev = stdDev
    }
}

public struct Pair<Value: Sendable>: Sendable {
    public let re: Value
    public let im: Value
    public init(_ re: Value, _ im: Value) { self.re = re; self.im = im }
    public func map<T: Sendable>(_ transform: (Value) -> T) -> Pair<T> {
        Pair<T>(transform(re), transform(im))
    }
}

public enum WarningKind: Int32, Sendable {
    case none = 0, nearLimit = 1, outsideCalibration = 2
}

public struct Uncertain: Sendable {
    public let value: Double
    public let stdDev: Double
    public let warning: WarningKind
    public let input: String
    internal init(_ value: rm_edl_uncertain_t) {
        self.value = value.value
        stdDev = value.std_dev
        warning = WarningKind(rawValue: value.warning_kind) ?? .none
        input = text(value.warning_input, value.warning_input_len)
    }
}

public struct Propagated<Value: Sendable>: Sendable {
    public let value: Value
    public let gradient: [Double]
}

public enum ErrorKind: Int32, Sendable {
    case nullPointer = 1, internalError = 2, badArgument = 3, lengthMismatch = 4
    case outOfRange = 10, notFinite = 11, badSetting = 12
    case badStdDev = 20, badCorrelation = 21, unavailable = 22
    case unknownKey = 30, unknownSet = 31, badNumber = 32, configOutOfRange = 33
    case negativeStdDev = 34, badSyntax = 35, tooDeep = 36
    case duplicateKey = 37, duplicateSection = 38, notSupported = 39
}

public struct EdlError: Error, Sendable, CustomStringConvertible {
    public let kind: ErrorKind
    public let argument: String
    public let reason: String
    public let line: UInt32
    public let start: UInt32
    public let end: UInt32
    public let index: Int?
    public var description: String {
        "\(kind): \(argument): \(reason) (line \(line), bytes \(start)..<\(end))"
    }
}

internal func text(_ pointer: UnsafePointer<UInt8>?, _ count: Int) -> String {
    guard let pointer, count > 0 else { return "" }
    return String(decoding: UnsafeBufferPointer(start: pointer, count: count), as: UTF8.self)
}

internal func check(_ status: Int32, _ detail: rm_edl_detail_t, index: Int? = nil) throws {
    if status != 0 {
        throw EdlError(kind: ErrorKind(rawValue: status) ?? .internalError,
                       argument: text(detail.argument, detail.argument_len),
                       reason: text(detail.reason, detail.reason_len), line: detail.line,
                       start: detail.start, end: detail.end, index: index)
    }
}

internal func requireCount(_ actual: Int, _ expected: Int) throws {
    if actual != expected {
        throw EdlError(kind: .lengthMismatch, argument: "array", reason: "expected \(expected), got \(actual)",
                       line: 0, start: 0, end: 0, index: nil)
    }
}

internal func withText<T>(_ value: String, _ body: (UnsafeBufferPointer<UInt8>) throws -> T) rethrows -> T {
    // Keep a non-null pointer even for empty text; the C boundary checks pointer validity.
    let bytes = Array(value.utf8) + [0]
    return try bytes.withUnsafeBufferPointer {
        try body(UnsafeBufferPointer(start: $0.baseAddress, count: $0.count - 1))
    }
}
