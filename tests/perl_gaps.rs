//! Perl replay checks are optional in the standalone Rust archive.
use std::ffi::{OsStr, OsString};
use std::path::Path;

fn perl5lib(home: Option<&OsStr>, existing: Option<&OsStr>) -> Option<OsString> {
    let Some(home) = home else {
        return existing.map(OsStr::to_os_string);
    };
    let local = Path::new(home).join("perl5/lib/perl5");
    let paths = core::iter::once(local).chain(
        existing
            .filter(|value| !value.is_empty())
            .into_iter()
            .flat_map(std::env::split_paths),
    );
    Some(std::env::join_paths(paths).expect("Perl module paths must form a search path"))
}

#[test]
fn perl_module_path_includes_local_install_and_preserves_existing_paths() {
    // Given local and explicit module folders, when preparing the replay runner,
    // then the gate's local installation precedes all existing search folders.
    let home = Path::new("test-home");
    let existing = std::env::join_paths(["custom-modules", "other-modules"])
        .expect("test module folders must form a search path");
    let actual = perl5lib(Some(home.as_os_str()), Some(&existing))
        .expect("a home folder supplies a module path");
    assert_eq!(
        std::env::split_paths(&actual).collect::<Vec<_>>(),
        [
            home.join("perl5/lib/perl5"),
            Path::new("custom-modules").to_path_buf(),
            Path::new("other-modules").to_path_buf(),
        ]
    );
    assert_eq!(perl5lib(None, Some(&existing)), Some(existing));
    assert_eq!(perl5lib(None, None), None);
    assert_eq!(
        perl5lib(Some(home.as_os_str()), None),
        Some(home.join("perl5/lib/perl5").into_os_string())
    );
    assert_eq!(
        perl5lib(Some(home.as_os_str()), Some(OsStr::new(""))),
        perl5lib(Some(home.as_os_str()), None)
    );
}

#[test]
fn perl_gap_replays() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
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
    // Match the Perl gate setup even when Cargo runs before its PERL5LIB export.
    let mut runner = std::process::Command::new("prove");
    if let Some(path) = perl5lib(
        std::env::var_os("HOME").as_deref(),
        std::env::var_os("PERL5LIB").as_deref(),
    ) {
        runner.env("PERL5LIB", path);
    }
    let output = runner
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
