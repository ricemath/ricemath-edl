//! Given the random checker, its stand-in and header checks prove replay and fail-closed behavior.
use std::path::Path;
use std::process::Command;

#[test]
fn random_check_contract() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    // Repository tooling is absent from the published crate.
    if !root.join("tools/parts.py").exists() {
        return;
    }
    let output = Command::new("python3")
        .args(["-I", "tools/random_check.py", "--self-test"])
        .current_dir(root)
        .output()
        .expect("python3 is required for the random checker");
    assert!(output.status.success(), "{}{}", String::from_utf8_lossy(&output.stdout), String::from_utf8_lossy(&output.stderr));
    assert!(String::from_utf8_lossy(&output.stdout).contains("self-test: passed"));
}
