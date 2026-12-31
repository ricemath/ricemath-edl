//! Execute the task guides and check that a changed result is rejected.
use std::path::Path;
use std::process::Command;

#[test]
fn task_guides_run_and_wrong_results_fail() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("docs/guide").is_dir() {
        println!("SKIP: docs/guide is absent from the packaged crate");
        return;
    }
    assert!(root.join("tools/document_examples.py").is_file());
    let output = Command::new("python3")
        .args(["-I", "tools/document_examples.py", "--self-test"])
        .current_dir(root)
        .output()
        .expect("the guide example checker runs");
    assert!(
        output.status.success(),
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(String::from_utf8_lossy(&output.stdout).contains("guide examples: ok"));
    assert!(String::from_utf8_lossy(&output.stdout).contains("wrong results: rejected"));
}
