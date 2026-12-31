//! MATLAB coverage of the plain C entry points in the language gaps task.
#[test]
fn matlab_requested_functions_have_coverage() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("matlab").is_dir() || !root.join("tools").is_dir() {
        println!("MATLAB repository checks skipped in the packaged crate");
        return;
    }
    let output = std::process::Command::new("python3")
        .args(["-I", "tools/check_language_functions.py"])
        .current_dir(root)
        .output()
        .expect("the repository coverage checker must run");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let gaps = root.join("tools/language_gaps/matlab.txt");
    assert!(!gaps.exists(), "all 28 MATLAB gaps must be closed");
}
