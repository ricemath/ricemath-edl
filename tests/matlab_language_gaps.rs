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

/// Given generated MATLAB calls, when reading the page, then each has a short call entry.
#[test]
fn matlab_generated_calls_are_documented() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let package = root.join("matlab/+ricemath/+edl");
    if !package.is_dir() {
        println!("MATLAB page checks skipped in the packaged crate");
        return;
    }
    let page = std::fs::read_to_string(root.join("matlab/README.md"))
        .expect("MATLAB package has its user page");
    for entry in std::fs::read_dir(package).expect("MATLAB package is readable") {
        let path = entry.expect("MATLAB package entry is readable").path();
        if path.extension().and_then(|s| s.to_str()) != Some("m") {
            continue;
        }
        let text = std::fs::read_to_string(&path).expect("MATLAB call is readable");
        if text.starts_with("% Generated") {
            let name = path
                .file_stem()
                .and_then(|s| s.to_str())
                .expect("MATLAB call has a name");
            assert!(
                page.contains(&format!("`{name}(")),
                "undocumented MATLAB call: {name}"
            );
        }
    }
}
