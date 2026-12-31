//! npm packaging and workflow contracts, checked only in a repository checkout.
use std::{fs, path::PathBuf};

fn repository() -> Option<PathBuf> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    if root.join(".github").is_dir() {
        Some(root)
    } else {
        let _ = std::io::Write::write_all(
            &mut std::io::stdout(),
            b"SKIP: npm repository files are absent from the crate archive\n",
        );
        None
    }
}

#[test]
fn npm_package_is_public_and_built_by_the_existing_script() {
    let Some(root) = repository() else { return };
    let package = fs::read_to_string(root.join("wasm/js/package.json")).unwrap();
    assert!(!package.contains("\"private\""));
    assert!(package.contains("\"publishConfig\""));
    assert!(package.contains("\"node\": \">=22\""));
    let build = fs::read_to_string(root.join("wasm/build.sh")).unwrap();
    assert!(build.contains("wasm/js/edl.wasm"));
    assert!(build.contains("cp LICENSE-MIT LICENSE-APACHE NOTICE wasm/js/"));
}

#[test]
fn npm_manual_run_only_dry_runs_and_only_tags_can_publish() {
    let Some(root) = repository() else { return };
    let text = fs::read_to_string(root.join(".github/workflows/npm.yml")).unwrap();
    assert!(text.contains("tags: ['npm-v*']"));
    assert!(text.contains("workflow_dispatch:"));
    let (build, publish) = text.split_once("\n  publish:\n").unwrap();
    assert!(!build.contains("id-token: write"));
    assert!(build.contains("if: github.event_name == 'workflow_dispatch'\n"));
    let commands: Vec<_> = build
        .lines()
        .filter(|line| line.contains("run: npm publish"))
        .collect();
    assert_eq!(
        commands,
        ["        run: npm publish --dry-run --access public"]
    );
    assert!(publish.contains("needs: build\n"));
    assert!(
        publish.contains("if: github.ref_type == 'tag' && startsWith(github.ref_name, 'npm-v')\n")
    );
    assert!(publish.contains("environment: npm\n"));
    assert_eq!(text.matches("id-token: write").count(), 1);
    assert!(publish.contains("id-token: write"));
    assert!(publish.contains(
        "- if: github.event_name == 'push'\n        run: npm publish --provenance --access public"
    ));
    assert!(build.contains("npm-v${v}"));
    assert!(build.contains("node --test wasm/tests/package.mjs"));
    assert_eq!(text.matches("bash wasm/build.sh").count(), 2);
}
