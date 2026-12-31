//! CPAN distribution files and release safeguards, checked only in the repository.
use std::fs;
use std::path::Path;

#[test]
fn cpan_archive_has_metadata_tests_and_safe_workflow() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("perl").is_dir() {
        eprintln!("SKIP: Perl distribution is not in the crate archive");
        return;
    }
    for path in [
        "perl/Changes",
        "perl/LICENSE",
        "perl/t/loader.t",
        "perl/t/smoke.t",
    ] {
        assert!(root.join(path).is_file(), "missing {path}");
    }
    let makefile = fs::read_to_string(root.join("perl/Makefile.PL")).unwrap();
    assert!(makefile.contains("Kevin J. Rice <info@ricemath.com>"));
    assert!(makefile.contains("apache_2_0"));
    assert!(makefile.contains("FFI::CheckLib"));
    assert!(!makefile.contains("'Alien::RiceMath' =>"));
    let license = fs::read_to_string(root.join("perl/LICENSE")).unwrap();
    for path in ["LICENSE-MIT", "LICENSE-APACHE"] {
        assert!(license.contains(&fs::read_to_string(root.join(path)).unwrap()));
    }
    if !root.join(".github").is_dir() {
        eprintln!("SKIP: workflows are not in this package");
        return;
    }
    let workflow = fs::read_to_string(root.join(".github/workflows/cpan.yml")).unwrap();
    assert!(workflow.contains("needs: test"));
    assert!(workflow.contains("environment: cpan"));
    assert!(workflow.contains("github.event_name == 'push' && (startsWith(github.ref, 'refs/tags/v') || startsWith(github.ref, 'refs/tags/perl-v'))"));
    assert!(workflow.contains("MATH_RICEMATH_EDL_LIB="));
    assert!(workflow.contains("make distcheck"));
    assert!(workflow.contains("make dist"));
    assert!(workflow.contains("if: steps.metacpan.outputs.exists != 'true'"));
    assert!(workflow.contains("Math-RiceMath-Edl-$version"));
    assert!(!workflow.contains("Math-RiceMath-Edl-v"));
}
