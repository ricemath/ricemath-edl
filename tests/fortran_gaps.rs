//! The thirteen Fortran gaps must have real C bindings.
#[test]
fn fortran_task_functions_have_c_bindings() {
    // Given the task functions, when inspecting the Fortran sources, then all have C bindings.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("fortran").is_dir() {
        println!("fortran/ is absent; skipped");
        return;
    }
    let source = [
        "fortran/src/ricemath_edl_generated.f90",
        "fortran/src/ricemath_edl_base.f90",
    ]
    .map(|p| std::fs::read_to_string(root.join(p)).unwrap())
    .join("\n");
    for name in [
        "entry_ballistic_entry_speed_batch",
        "heating_convective_heat_flux_batch",
        "heating_mixture_coefficient",
        "parachute_canopy_diameter_batch",
        "parachute_descent_rate_batch",
        "parachute_drag_area_for_rate_batch",
        "parachute_filling_time_batch",
        "parachute_landing_ellipse",
        "parachute_wind_drift",
        "parachute_within_deployment_limits",
        "plasma_plasma_attenuation_db_per_m_batch",
        "plasma_plasma_frequency_batch",
        "settings_validate",
    ] {
        assert!(
            source.contains(&format!("name='rm_edl_{name}'")),
            "missing {name}"
        );
    }
}

/// Given the C library, when replaying Fortran tests, then oracle and edge cases pass.
#[test]
#[ignore = "requires the built C library and the Fortran toolchain"]
fn fortran_oracle_replays_and_edge_cases() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("fortran").is_dir() {
        println!("fortran/ is absent; skipped");
        return;
    }
    let lib = root.join("target/debug");
    let out = std::process::Command::new("fpm")
        .args([
            "test",
            "--flag",
            "-std=f2018 -Wall -Wextra -Werror",
            "--link-flag",
        ])
        .arg(format!(
            "-Wl,--no-as-needed -L{0} -lricemath_edl_capi -Wl,-rpath,{0} -lm -ldl -lpthread",
            lib.display()
        ))
        .current_dir(root.join("fortran"))
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    print!("{}", String::from_utf8_lossy(&out.stdout));
}
