//! Perl replay checks are optional in the standalone Rust archive.
#[test]
fn perl_gap_replays() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("perl/t/gaps.t").is_file() {
        println!("Perl replay tests are absent from the standalone crate");
        return;
    }
    let bindings = std::fs::read_to_string(root.join("perl/lib/Math/RiceMath/Edl/Functions.pm"))
        .expect("generated Perl bindings must be present");
    for name in [
        "ballistic_entry_speed_batch",
        "convective_heat_flux_batch",
        "canopy_diameter_batch",
        "descent_rate_batch",
        "drag_area_for_rate_batch",
        "filling_time_batch",
        "plasma_attenuation_db_per_m_batch",
        "plasma_frequency_batch",
        "mixture_coefficient",
        "landing_ellipse",
        "wind_drift",
        "within_deployment_limits",
        "is_blacked_out",
        "is_blacked_out_with",
    ] {
        assert!(bindings.contains(name), "missing Perl binding: {name}");
    }
    if !root.join("target/debug/libricemath_edl_capi.so").is_file()
        && std::env::var_os("MATH_RICEMATH_EDL_LIB").is_none()
    {
        println!(
            "C shared library is absent; the Perl gate runs the replay tests after building it"
        );
        return;
    }
    let output = std::process::Command::new("prove")
        .args(["-l", "-r", "t"])
        .current_dir(root.join("perl"))
        .output()
        .expect("Perl replay runner must be installed");
    println!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(
        output.status.success(),
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}
