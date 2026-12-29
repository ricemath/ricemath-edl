import CRiceMathEdl

public struct DeploymentLimits: Sendable {
    public let machMin: Double
    public let machMax: Double
    public let dynamicPressureMinPa: Double
    public let dynamicPressureMaxPa: Double
    public init(machMin: Double, machMax: Double,
                dynamicPressureMinPa: Double, dynamicPressureMaxPa: Double) {
        self.machMin = machMin; self.machMax = machMax
        self.dynamicPressureMinPa = dynamicPressureMinPa
        self.dynamicPressureMaxPa = dynamicPressureMaxPa
    }
}
public struct LimitCheck: Sendable {
    public let machMin: Bool
    public let machMax: Bool
    public let dynamicPressureMin: Bool
    public let dynamicPressureMax: Bool
    public let all: Bool
}
public struct WindDrift: Sendable {
    public let eastM: Double
    public let northM: Double
    public let timeS: Double
}
public struct LandingEllipse: Sendable {
    public let majorM: Double
    public let minorM: Double
    public let angleRad: Double
    public let shareInside: Double
}

extension Edl {
    public static func isBlackedOut(_ electronDensity: Double, _ frequency: Double,
                                   settings: Settings? = nil) throws -> Bool {
        var out: Int32 = 0
        var detail = rm_edl_detail_t()
        if let settings {
            try check(rm_edl_plasma_is_blacked_out_with(settings.pointer, electronDensity,
                                                       frequency, &out, &detail), detail)
        } else {
            try check(rm_edl_plasma_is_blacked_out(electronDensity, frequency, &out, &detail), detail)
        }
        return out != 0
    }
    public static func isBlackedOut(_ electronDensity: Float, _ frequency: Float,
                                   settings: Settings? = nil) throws -> Bool {
        try isBlackedOut(Double(electronDensity), Double(frequency), settings: settings)
    }
    public static func withinDeploymentLimits(_ mach: Double, _ pressurePa: Double,
                                               _ limits: DeploymentLimits) throws -> LimitCheck {
        var limits = rm_edl_deployment_limits_t(
            mach_min: limits.machMin, mach_max: limits.machMax,
            dynamic_pressure_min_pa: limits.dynamicPressureMinPa,
            dynamic_pressure_max_pa: limits.dynamicPressureMaxPa)
        var out = rm_edl_limit_check_t()
        var detail = rm_edl_detail_t()
        try check(rm_edl_parachute_within_deployment_limits(mach, pressurePa, &limits,
                                                           &out, &detail), detail)
        return LimitCheck(machMin: out.mach_min != 0, machMax: out.mach_max != 0,
                          dynamicPressureMin: out.dynamic_pressure_min != 0,
                          dynamicPressureMax: out.dynamic_pressure_max != 0, all: out.all != 0)
    }
    public static func windDrift(_ heightsM: [Double], _ ratesMPerS: [Double],
                                 _ eastMPerS: [Double], _ northMPerS: [Double]) throws -> WindDrift {
        for count in [ratesMPerS.count, eastMPerS.count, northMPerS.count] {
            try requireCount(count, heightsM.count)
        }
        // The C interface requires valid pointers even for an empty input.
        let heights = heightsM.isEmpty ? [0] : heightsM
        let rates = ratesMPerS.isEmpty ? [0] : ratesMPerS
        let east = eastMPerS.isEmpty ? [0] : eastMPerS
        let north = northMPerS.isEmpty ? [0] : northMPerS
        var out = rm_edl_wind_drift_t()
        var detail = rm_edl_detail_t()
        try check(rm_edl_parachute_wind_drift(heights, rates, east, north, heightsM.count,
                                              &out, &detail), detail)
        return WindDrift(eastM: out.east_m, northM: out.north_m, timeS: out.time_s)
    }
    public static func landingEllipse(_ covarianceM2: [Double], _ k: Double) throws -> LandingEllipse {
        try requireCount(covarianceM2.count, 4)
        var out = rm_edl_landing_ellipse_t()
        var detail = rm_edl_detail_t()
        try check(rm_edl_parachute_landing_ellipse(covarianceM2, k, &out, &detail), detail)
        return LandingEllipse(majorM: out.major_m, minorM: out.minor_m,
                              angleRad: out.angle_rad, shareInside: out.share_inside)
    }
    public static func mixtureCoefficient(_ keys: [String], _ fractions: [Double]) throws -> Measured {
        try requireCount(fractions.count, keys.count)
        let storage = keys.map { key -> UnsafeMutablePointer<UInt8> in
            let bytes = Array(key.utf8) + [0]
            let pointer = UnsafeMutablePointer<UInt8>.allocate(capacity: bytes.count)
            pointer.initialize(from: bytes, count: bytes.count)
            return pointer
        }
        defer { for pointer in storage { pointer.deallocate() } }
        var pointers = storage.map { Optional(UnsafePointer($0)) }
        var lengths = keys.map { $0.utf8.count }
        var fractions = fractions
        if pointers.isEmpty { pointers = [nil]; lengths = [0]; fractions = [0] }
        var out = rm_edl_measured_t()
        var detail = rm_edl_detail_t()
        try check(rm_edl_heating_mixture_coefficient(pointers, lengths, fractions, keys.count,
                                                    &out, &detail), detail)
        return Measured(out.value, out.std_dev)
    }
}

extension Edl {
    public static func withinDeploymentLimits(_ mach: Float, _ pressurePa: Float,
                                               _ limits: DeploymentLimits) throws -> LimitCheck {
        try withinDeploymentLimits(Double(mach), Double(pressurePa), limits)
    }
    public static func windDrift(_ heightsM: [Float], _ ratesMPerS: [Float],
                                 _ eastMPerS: [Float], _ northMPerS: [Float]) throws -> WindDrift {
        try windDrift(heightsM.map(Double.init), ratesMPerS.map(Double.init),
                      eastMPerS.map(Double.init), northMPerS.map(Double.init))
    }
    public static func landingEllipse(_ covarianceM2: [Float], _ k: Float) throws -> LandingEllipse {
        try landingEllipse(covarianceM2.map(Double.init), Double(k))
    }
    public static func mixtureCoefficient(_ keys: [String], _ fractions: [Float]) throws -> Measured {
        try mixtureCoefficient(keys, fractions.map(Double.init))
    }
}
