//! The worked examples page: its checker runs each example and fails for a wrong number.
use std::process::Command;

#[test]
fn worked_examples_check_passes_and_catches_a_wrong_number() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("docs/pages").is_dir() {
        let _ = std::io::Write::write_fmt(
            &mut std::io::stdout(),
            format_args!("SKIP: docs/pages is not in the packaged crate\n"),
        );
        return;
    }
    let page = std::fs::read_to_string(root.join("docs/pages/examples.md")).expect("page exists");
    assert!(page.starts_with("# Worked examples\n"));
    assert!(page.contains("<!-- user-page -->"));
    if !root.join("target/debug/libricemath_edl_capi.so").is_file() {
        let _ = std::io::Write::write_fmt(
            &mut std::io::stdout(),
            format_args!("SKIP: C shared library is built by the worked examples gate step\n"),
        );
        return;
    }
    let program = Command::new("python3").arg("--version").output();
    if program.is_err() {
        let _ = std::io::Write::write_fmt(
            &mut std::io::stdout(),
            format_args!("SKIP: python3 cannot start\n"),
        );
        return;
    }
    let out = Command::new("python3")
        .args(["-I", "tools/check_examples.py", "--self-test"])
        .current_dir(root)
        .output()
        .expect("checker runs");
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(String::from_utf8_lossy(&out.stdout).contains("worked examples self-test: ok"));
}
