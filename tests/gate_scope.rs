//! The gate scope program passes its own self-test (skipped when python3 or the file is missing).

use std::path::Path;
use std::process::Command;

#[test]
fn gate_scope_self_test_passes() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("tools/gate_scope.py").exists() {
        eprintln!("skipped: tools/gate_scope.py is not in this package");
        return;
    }
    let run = Command::new("python3")
        .args(["-I", "tools/gate_scope.py", "--self-test"])
        .current_dir(root)
        .output();
    match run {
        Ok(out) => assert!(
            out.status.success(),
            "self-test failed: {}",
            String::from_utf8_lossy(&out.stdout)
        ),
        Err(_) => eprintln!("skipped: python3 is not available"),
    }
}
