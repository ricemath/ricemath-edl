//! Property tests with a fixed seed: laws, symmetry and round trips. A failure gives the seed case.

use ricemath_edl::batch::descent_rate_batch;
use ricemath_edl::entry::*;
use ricemath_edl::heating::*;
use ricemath_edl::parachute::*;
use ricemath_edl::plasma::*;
use ricemath_edl::*;

const CASES: u32 = 2000;

/// The xorshift64 generator. Each test has its own fixed seed.
struct Random(u64);

impl Random {
    /// A number in `low..high`.
    fn number(&mut self, low: f64, high: f64) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        let top = u32::try_from(self.0 >> 32).unwrap();
        low + (high - low) * f64::from(top) / 4_294_967_296.0
    }
}

impl Random {
    /// A whole number in `1..=high`.
    fn whole(&mut self, high: u32) -> u32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        u32::try_from(self.0 >> 32).unwrap() % high + 1
    }
}

/// Runs a law with `N` random numbers in the given limits.
fn law<const N: usize>(seed: u64, limits: [(f64, f64); N], check: impl Fn([f64; N])) {
    let mut random = Random(seed);
    for _ in 0..CASES {
        check(limits.map(|(low, high)| random.number(low, high)));
    }
}

fn close(what: &str, got: f64, want: f64, tolerance: f64) {
    assert!(
        (got - want).abs() <= tolerance * want.abs(),
        "{what}: {got:e}, not {want:e}"
    );
}

/// A few units in the last place: the functions do a handful of operations, each with at most 1 ulp error.
const ULP: f64 = 1.0e-13;

#[test]
fn entry_peak_speed_is_a_fixed_part_of_the_entry_speed() {
    // The peak speed is the entry speed times exp(-1/2), so the speed is a scale law.
    law(13, [(1.0e3, 1.2e4), (1.5, 4.0)], |[v, k]| {
        let a = ballistic_peak_speed(v).unwrap();
        let b = ballistic_peak_speed(v * k).unwrap();
        close("scale", b, a * k, ULP);
        close("exp(-1/2)", a, v * (-0.5_f64).exp(), 1.0e-12);
    });
}

#[test]
fn entry_ballistic_coefficient_is_linear_in_mass_and_symmetric() {
    law(
        17,
        [(10.0, 1.0e3), (0.5, 2.0), (0.1, 10.0), (1.5, 9.0)],
        |[m, c, a, k]| {
            let b = ballistic_coefficient(m, c, a).unwrap();
            close(
                "mass",
                ballistic_coefficient(m * k, c, a).unwrap(),
                b * k,
                ULP,
            );
            close("symmetry", ballistic_coefficient(m, a, c).unwrap(), b, ULP);
        },
    );
}

#[test]
fn entry_deceleration_in_g_is_the_deceleration_over_standard_gravity() {
    law(
        19,
        [(5.0e3, 1.4e4), (-0.5, -0.05), (6.0e3, 1.2e4)],
        |[v, g, h]| {
            let a = ballistic_peak_deceleration(v, g, h).unwrap();
            let in_g = ballistic_peak_deceleration_g(v, g, h).unwrap();
            close("g", in_g * 9.806_65, a, 1.0e-12);
            // The deceleration grows with the square of the speed.
            close(
                "v^2",
                ballistic_peak_deceleration(2.0 * v, g, h).unwrap(),
                4.0 * a,
                ULP,
            );
        },
    );
}

#[test]
fn heating_ablation_laws() {
    law(
        23,
        [(1.0e6, 1.0e8), (1.0e6, 5.0e7), (100.0, 3.0e3), (1.5, 8.0)],
        |[q, h, rho, k]| {
            let m = ablated_mass_per_area(q, h).unwrap();
            close(
                "scale",
                ablated_mass_per_area(q * k, h).unwrap(),
                m * k,
                ULP,
            );
            close(
                "inverse",
                ablated_mass_per_area(q, h * k).unwrap(),
                m / k,
                ULP,
            );
            close("depth", recession_depth(q, h, rho).unwrap(), m / rho, ULP);
        },
    );
}

#[test]
fn heating_temperature_follows_the_fourth_root_of_the_flux() {
    // The wall radiates eps sigma T^4, so 16 times the flux gives twice the temperature.
    law(29, [(1.0e4, 1.0e7), (0.1, 1.0)], |[q, e]| {
        let t = radiative_equilibrium_temperature(q, e).unwrap();
        close(
            "16 q",
            radiative_equilibrium_temperature(16.0 * q, e).unwrap(),
            2.0 * t,
            1.0e-12,
        );
        close(
            "16 eps",
            radiative_equilibrium_temperature(q, e / 16.0).unwrap(),
            2.0 * t,
            1.0e-12,
        );
    });
}

#[test]
fn heating_convective_flux_scales_with_density_and_radius() {
    // q = k sqrt(rho / R) v^3: four times the density gives twice the flux, four times the radius half of it.
    law(
        31,
        [(1.0e-5, 1.0e-3), (3.0e3, 9.0e3), (0.2, 3.0)],
        |[d, v, r]| {
            let q = convective_heat_flux(d, v, r, &SUTTON_GRAVES_MARS).unwrap();
            let by = |d, r| convective_heat_flux(d, v, r, &SUTTON_GRAVES_MARS).unwrap();
            close("density", by(4.0 * d, r), 2.0 * q, 1.0e-12);
            close("radius", by(d, 4.0 * r), 0.5 * q, 1.0e-12);
        },
    );
}

#[test]
fn parachute_descent_rate_and_drag_area_are_inverse_functions() {
    law(
        37,
        [(20.0, 2.0e3), (3.0, 25.0), (0.01, 1.3), (1.0, 500.0)],
        |[m, g, rho, area]| {
            let rate = descent_rate(m, g, rho, area).unwrap();
            close(
                "round trip",
                drag_area_for_rate(m, g, rho, rate).unwrap(),
                area,
                1.0e-12,
            );
            // The batch call has the bits of the plain call.
            let mut out = [0.0];
            let r = descent_rate_batch(&[m], &[g], &[rho], &[area], &mut out);
            assert_eq!(r, Ok(None));
            assert_eq!(out[0].to_bits(), rate.to_bits());
        },
    );
}

#[test]
fn parachute_opening_load_in_g_and_canopy_diameter() {
    law(
        41,
        [
            (100.0, 2.0e3),
            (1.0, 100.0),
            (1.0, 2.0),
            (0.5, 1.0),
            (20.0, 2.0e3),
        ],
        |[q, a, x, r, m]| {
            let f = opening_load(q, a, x, r).unwrap();
            close("force", f, q * a * x * r, ULP);
            // The load in g is the force over the weight, so double mass gives half the load.
            let g1 = opening_load_g(q, a, x, r, m).unwrap();
            close(
                "mass",
                opening_load_g(q, a, x, r, 2.0 * m).unwrap(),
                g1 / 2.0,
                ULP,
            );
            // The canopy area is 4 times the drag area over (pi cd): a symmetric law for the diameter.
            let d = canopy_diameter(a, r).unwrap();
            close(
                "diameter",
                canopy_diameter(4.0 * a, r).unwrap(),
                2.0 * d,
                ULP,
            );
        },
    );
}

#[test]
fn parachute_landing_ellipse_is_an_ordered_axis_pair() {
    law(
        43,
        [(0.5, 20.0), (0.5, 20.0), (-0.4, 0.4), (0.5, 3.0)],
        |[a, b, c, k]| {
            let e = landing_ellipse(&[[a, c], [c, b]], k).unwrap();
            assert!(e.major >= e.minor && e.minor >= 0.0, "order {e:?}");
            // The two half axes are k times the roots of the eigenvalues: their product is k^2 sqrt(det).
            close(
                "area",
                e.major * e.minor,
                k * k * (a * b - c * c).sqrt(),
                1.0e-12,
            );
            // The transposed covariance has the same axes.
            let t = landing_ellipse(&[[b, c], [c, a]], k).unwrap();
            close("swap", t.major, e.major, 1.0e-12);
        },
    );
}

#[test]
fn plasma_critical_density_inverts_the_plasma_frequency() {
    law(47, [(1.0e14, 1.0e19)], |[n]| {
        let f = plasma_frequency(n).unwrap();
        close(
            "round trip",
            critical_electron_density(f).unwrap(),
            n,
            1.0e-12,
        );
        // The frequency follows the square root of the density.
        close("sqrt", plasma_frequency(4.0 * n).unwrap(), 2.0 * f, ULP);
    });
}

#[test]
fn plasma_blackout_order_and_layer_attenuation() {
    law(
        53,
        [
            (1.0e14, 1.0e19),
            (1.0e9, 5.0e9),
            (1.0e7, 1.0e10),
            (0.01, 1.0),
            (1.5, 4.0),
        ],
        |[n, f, nu, t, k]| {
            // Below the critical density the signal passes; above it the signal is blocked.
            let critical = critical_electron_density(f).unwrap();
            assert_eq!(
                is_blacked_out(n, f).unwrap(),
                n > critical,
                "n={n:e} f={f:e}"
            );
            // The attenuation of a layer is the rate times the thickness.
            let rate = plasma_attenuation_db_per_m(n, f, nu).unwrap();
            close(
                "layer",
                layer_attenuation_db(n, f, nu, t).unwrap(),
                rate * t,
                ULP,
            );
            close(
                "thick",
                layer_attenuation_db(n, f, nu, k * t).unwrap(),
                k * rate * t,
                ULP,
            );
        },
    );
}

#[test]
fn plasma_ionization_rises_with_temperature_and_falls_with_pressure() {
    law(59, [(5.0e3, 1.2e4), (1.0e3, 1.0e5)], |[t, p]| {
        let x = |t, p| ionization_fraction(t, p, 14.534, 2.25).unwrap();
        assert!(x(t * 1.1, p) > x(t, p), "temperature t={t} p={p}");
        assert!(x(t, p * 1.5) < x(t, p), "pressure t={t} p={p}");
        assert!((0.0..=1.0).contains(&x(t, p)));
    });
}

#[test]
fn uncertain_log10_and_linear_are_inverse_functions() {
    law(61, [(1.0e-3, 1.0e3)], |[x]| {
        let dex = log10_from_linear(Measured::exact(x)).unwrap();
        let back = linear_from_log10(dex).0;
        close("round trip", back, x, 1.0e-12);
    });
}

#[test]
fn settings_fraction_is_the_quotient() {
    let key = "constants.gravitational_constant";
    let mut random = Random(67);
    for _ in 0..CASES {
        let (num, den) = (random.whole(1_000_000), random.whole(1_000_000));
        let mut s = Settings::DEFAULT;
        s.set_fraction(key, i64::from(num), i64::from(den)).unwrap();
        let want = f64::from(num) / f64::from(den);
        close("fraction", s.get(key).unwrap().value(), want, 1.0e-15);
    }
}

#[test]
fn settings_text_gives_the_same_settings_back() {
    // The text round trip takes about 50 ms in a debug build, so this law runs 40 cases and not 2000.
    let key = "constants.gravitational_constant";
    let mut random = Random(71);
    for _ in 0..40 {
        let (num, den) = (random.whole(1_000_000), random.whole(1_000_000));
        let mut s = Settings::DEFAULT;
        s.set_fraction(key, i64::from(num), i64::from(den)).unwrap();
        let again = Settings::from_yaml(&s.yaml().to_string()).unwrap();
        assert_eq!(again.fingerprint(), s.fingerprint(), "{num}/{den}");
    }
}
