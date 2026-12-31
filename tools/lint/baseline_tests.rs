//! Regression checks for lint baselines assembled from writer parts.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

type TestResult = Result<(), Box<dyn core::error::Error>>;

struct Tree(PathBuf);

impl Drop for Tree {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

impl Tree {
    fn new() -> Result<Self, Box<dyn core::error::Error>> {
        let root =
            std::env::temp_dir().join(format!("ricemath_lint_baseline_{}", std::process::id()));
        fs::create_dir(&root)?;
        let tree = Self(root);
        fs::create_dir_all(tree.0.join("tools/lint/baseline.d"))?;
        fs::create_dir_all(tree.0.join("src"))?;
        let repo = Path::new(env!("CARGO_MANIFEST_DIR"));
        for name in ["Cargo.toml", "tools/parts.py", "tools/lint/check_lints.py"] {
            fs::copy(repo.join(name), tree.0.join(name))?;
        }
        tree.write("src/lib.rs", "#![forbid(unsafe_code)]\n")?;
        tree.write("tools/lint/baseline.d/_frame.txt", "src/lib.rs 1\n")?;
        tree.write("tools/lint/baseline.d/cleanup.txt", "-src/lib.rs\n")?;
        Ok(tree)
    }

    fn write(&self, name: &str, text: &str) -> std::io::Result<()> {
        fs::write(self.0.join(name), text)
    }

    fn run(&self) -> std::io::Result<Output> {
        Command::new("python3")
            .args(["-I", "tools/lint/check_lints.py"])
            .current_dir(&self.0)
            .output()
    }
}

#[test]
fn baseline_uses_writer_overrides_with_or_without_a_joined_file() -> TestResult {
    let tree = Tree::new()?;
    // Given a removed exception, the writer deletion must override the frame.
    let output = tree.run()?;
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(String::from_utf8_lossy(&output.stdout).contains("0 exceptions"));

    // A generated copy must not be counted a second time, even when stale.
    tree.write("tools/lint/baseline.txt", "src/lib.rs 1\n")?;
    assert!(tree.run()?.status.success());

    // A writer can replace the frame count; an unmatched count still fails.
    tree.write("tools/lint/baseline.d/cleanup.txt", "src/lib.rs 2\n")?;
    tree.write(
        "src/lib.rs",
        concat!("#![forbid(unsafe_code)]\n#", "[expect(dead_code, unused_variables, reason = \"lint-check scenario\")]\nfn sample() {}\n"),
    )?;
    assert!(tree.run()?.status.success());
    tree.write("tools/lint/baseline.d/cleanup.txt", "src/lib.rs 1\n")?;
    let output = tree.run()?;
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("does not agree"));

    // A matching count never excuses an exception without a reason.
    tree.write(
        "src/lib.rs",
        concat!(
            "#![forbid(unsafe_code)]\n#",
            "[expect(dead_code)]\nfn sample() {}\n"
        ),
    )?;
    let output = tree.run()?;
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("write expect with a reason"));
    Ok(())
}
