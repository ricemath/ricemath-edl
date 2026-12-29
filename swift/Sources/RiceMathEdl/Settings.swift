import CRiceMathEdl

/// An owned settings block. Use a separate instance in each thread that changes settings.
public final class Settings {
    private let storage: UnsafeMutableRawPointer
    internal var pointer: OpaquePointer { OpaquePointer(storage) }

    public init() throws {
        let memory = UnsafeMutableRawPointer.allocate(
            byteCount: rm_edl_settings_size(), alignment: rm_edl_settings_align())
        var detail = rm_edl_detail_t()
        let status = rm_edl_settings_default(OpaquePointer(memory), &detail)
        if status != 0 {
            memory.deallocate()
            try check(status, detail)
        }
        storage = memory
    }
    deinit { storage.deallocate() }

    public func get(_ key: String) throws -> Measured {
        try withText(key) { key in
            var result = rm_edl_measured_t()
            var detail = rm_edl_detail_t()
            try check(rm_edl_settings_get(pointer, key.baseAddress, key.count, &result, &detail), detail)
            return Measured(result.value, result.std_dev)
        }
    }
    public func set(_ key: String, _ value: Measured) throws {
        try withText(key) { key in
            var detail = rm_edl_detail_t()
            try check(rm_edl_settings_set(pointer, key.baseAddress, key.count,
                                         value.value, value.stdDev, &detail), detail)
        }
    }
    public func setFraction(_ key: String, _ numerator: Int64, _ denominator: Int64) throws {
        try withText(key) { key in
            var detail = rm_edl_detail_t()
            try check(rm_edl_settings_set_fraction(pointer, key.baseAddress, key.count,
                                                  numerator, denominator, &detail), detail)
        }
    }
    public func setNamed(_ key: String, _ set: String) throws {
        try withText(key) { key in
            try withText(set) { set in
                var detail = rm_edl_detail_t()
                try check(rm_edl_settings_set_named(pointer, key.baseAddress, key.count,
                                                   set.baseAddress, set.count, &detail), detail)
            }
        }
    }
    @discardableResult public func applyYaml(_ value: String) throws -> Int {
        try withText(value) { value in
            var applied = 0
            var detail = rm_edl_detail_t()
            try check(rm_edl_settings_apply_yaml(pointer, value.baseAddress, value.count,
                                                 &applied, &detail), detail)
            return applied
        }
    }
    @discardableResult public func applyEnvText(_ value: String) throws -> Int {
        try withText(value) { value in
            var applied = 0
            var detail = rm_edl_detail_t()
            try check(rm_edl_settings_apply_env_text(pointer, value.baseAddress, value.count,
                                                     &applied, &detail), detail)
            return applied
        }
    }
    @discardableResult public func applyEnvVar(_ name: String, _ value: String) throws -> Bool {
        try withText(name) { name in
            try withText(value) { value in
                var applied: Int32 = 0
                var detail = rm_edl_detail_t()
                try check(rm_edl_settings_apply_env_var(pointer, name.baseAddress, name.count,
                                                        value.baseAddress, value.count,
                                                        &applied, &detail), detail)
                return applied != 0
            }
        }
    }
    public func yaml() throws -> String {
        var needed = 0
        var detail = rm_edl_detail_t()
        var first: UInt8 = 0
        try check(rm_edl_settings_yaml(pointer, &first, 0, &needed, &detail), detail)
        var bytes = [UInt8](repeating: 0, count: max(needed, 1))
        try check(rm_edl_settings_yaml(pointer, &bytes, bytes.count, &needed, &detail), detail)
        return String(decoding: bytes.prefix(needed), as: UTF8.self)
    }
    public func fingerprint() throws -> UInt64 {
        var out: UInt64 = 0
        var detail = rm_edl_detail_t()
        try check(rm_edl_settings_fingerprint(pointer, &out, &detail), detail)
        return out
    }
    public func validate() throws {
        var detail = rm_edl_detail_t()
        try check(rm_edl_settings_validate(pointer, &detail), detail)
    }
    public static func info() throws -> [SettingInfo] {
        try (0..<rm_edl_settings_info_count()).map { index in
            var out = rm_edl_setting_info_t()
            var detail = rm_edl_detail_t()
            try check(rm_edl_settings_info(index, &out, &detail), detail)
            return SettingInfo(key: text(out.key, out.key_len), unit: text(out.unit, out.unit_len),
                               citation: text(out.citation, out.citation_len),
                               locator: text(out.locator, out.locator_len),
                               text: text(out.text, out.text_len), exact: out.exact != 0)
        }
    }
}

public struct SettingInfo: Sendable {
    public let key: String
    public let unit: String
    public let citation: String
    public let locator: String
    public let text: String
    public let exact: Bool
}
