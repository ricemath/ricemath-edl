//! Perl replay checks are optional in the standalone Rust archive.
#[test]
fn perl_gap_replays() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("perl/t/gaps.t").is_file() {
        println!("Perl replay tests are absent from the standalone crate");
        return;
    }
    let output = std::process::Command::new("prove")
        .args(["-Iperl/lib", "perl/t/gaps.t"])
        .current_dir(root)
        .output()
        .expect("Perl replay runner must be installed");
    assert!(output.status.success(), "{}{}", String::from_utf8_lossy(&output.stdout), String::from_utf8_lossy(&output.stderr));
}
