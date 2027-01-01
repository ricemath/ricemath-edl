//! Repository-only regression for the R coverage task.
use std::{path::Path, process::Command};

#[test]
fn r_named_gaps_are_closed() {
    // Given the R package, when checking its coverage, then this task's names have no gaps.
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("tools/check_language_functions.py").is_file() {
        println!("R coverage check skipped: repository tools are absent");
        return;
    }
    let output = Command::new("python3")
        .args(["-I", "tools/check_language_functions.py"])
        .current_dir(root)
        .output()
        .expect("run repository coverage checker");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let gaps = std::fs::read_to_string(root.join("tools/language_gaps/r.txt")).unwrap_or_default();
    for name in [
        "entry_ballistic_entry_speed_batch",
        "heating_convective_heat_flux_batch",
        "heating_mixture_coefficient",
        "heating_radiative_equilibrium_temperature",
        "heating_radiative_equilibrium_temperature_propagate",
        "parachute_canopy_diameter_batch",
        "parachute_descent_rate_batch",
        "parachute_drag_area_for_rate_batch",
        "parachute_filling_time_batch",
        "parachute_landing_ellipse",
        "parachute_opening_load_g",
        "parachute_opening_load_g_propagate",
        "parachute_wind_drift",
        "parachute_within_deployment_limits",
        "plasma_critical_electron_density",
        "plasma_critical_electron_density_propagate",
        "plasma_debye_length",
        "plasma_debye_length_propagate",
        "plasma_electron_density",
        "plasma_electron_density_propagate",
        "plasma_ionization_fraction",
        "plasma_ionization_fraction_propagate",
        "plasma_is_blacked_out",
        "plasma_is_blacked_out_with",
        "plasma_layer_attenuation_db",
        "plasma_layer_attenuation_db_propagate",
        "plasma_plasma_attenuation_db_per_m",
        "plasma_plasma_attenuation_db_per_m_propagate",
        "plasma_plasma_attenuation_db_per_m_batch",
        "plasma_plasma_frequency",
        "plasma_plasma_frequency_propagate",
        "plasma_plasma_frequency_batch",
        "plasma_plasma_refractive_index",
        "plasma_plasma_refractive_index_propagate",
        "settings_validate",
    ] {
        assert!(!gaps.lines().any(|line| line == name), "R gap: {name}");
    }
}
