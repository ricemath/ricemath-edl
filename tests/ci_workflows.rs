//! Checks of the workflow files in `.github/workflows/`: the files exist, each action is pinned by
//! a full commit id, no file calls a workflow of another repository, no old macOS runner is used,
//! and the package names are the names of the Cargo files.

use std::fs;
use std::path::PathBuf;

const FILES: [&str; 9] = [
    "npm.yml",
    "nuget.yml",
    "ci.yml",
    "cpan.yml",
    "release.yml",
    "platform-tests.yml",
    "platform-wheels.yml",
    "release-ci.yml",
    "wheels.yml",
];

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn read(rel: &str) -> String {
    fs::read_to_string(root().join(rel)).unwrap_or_else(|e| panic!("cannot read {rel}: {e}"))
}

fn workflow(name: &str) -> String {
    read(&format!(".github/workflows/{name}"))
}

fn all_workflows() -> Vec<(String, String)> {
    let mut list: Vec<(String, String)> =
        FILES.iter().map(|n| (n.to_string(), workflow(n))).collect();
    list.push(("c-release.yml".to_string(), workflow("c-release.yml")));
    list.push(("maven.yml".to_string(), workflow("maven.yml")));
    list
}

fn package_name(manifest: &str) -> String {
    let text = read(manifest);
    for line in text.lines() {
        if let Some(rest) = line.trim().strip_prefix("name = \"") {
            return rest.trim_end_matches('"').to_string();
        }
    }
    panic!("no name in {manifest}");
}

#[test]
fn every_listed_workflow_file_exists() {
    for (name, text) in all_workflows() {
        assert!(!text.trim().is_empty(), "{name} is empty");
    }
}

#[test]
fn every_action_has_a_full_commit_id() {
    for (name, text) in all_workflows() {
        for line in text.lines() {
            let t = line.trim_start().trim_start_matches("- ");
            let Some(target) = t.strip_prefix("uses:") else {
                continue;
            };
            let target = target.trim();
            if target.starts_with("./") {
                continue;
            }
            let (_, id) = target
                .split_once('@')
                .unwrap_or_else(|| panic!("{name}: no @ in {line}"));
            let id = id.split_whitespace().next().unwrap_or("");
            assert!(
                id.len() == 40
                    && id
                        .bytes()
                        .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)),
                "{name}: action not pinned by a 40-digit commit id: {line}"
            );
        }
    }
}

#[test]
fn no_file_calls_a_workflow_of_another_repository() {
    for (name, text) in all_workflows() {
        for line in text.lines() {
            assert!(!line.contains("uses: ricemath/"), "{name}: {line}");
        }
    }
}

#[test]
fn no_old_macos_runner() {
    for (name, text) in all_workflows() {
        for old in ["macos-13", "macos-14"] {
            assert!(!text.contains(old), "{name} uses {old}");
        }
    }
}

#[test]
fn package_names_are_the_cargo_names() {
    let root_name = package_name("Cargo.toml");
    let capi = package_name("capi/Cargo.toml");
    let wasm = package_name("wasm/Cargo.toml");
    assert_eq!(root_name, "ricemath-edl");
    assert_eq!(capi, "ricemath-edl-capi");
    assert_eq!(wasm, "ricemath-edl-wasm");

    let tests = workflow("release-ci.yml");
    assert!(tests.contains(&format!("crate-name: {root_name}\n")));
    assert!(tests.contains(&format!("c-library-package: {capi}\n")));
    assert!(tests.contains(&format!("wasm-package: {wasm}\n")));

    let wheels = workflow("wheels.yml");
    assert!(wheels.contains(&format!("c-library-package: {capi}\n")));
    assert!(wheels.contains(&format!("library-stem: {}\n", capi.replace('-', "_"))));
    assert!(wheels.contains("c-library-dir: capi\n"));
    assert!(wheels.contains("package-kind: ctypes\n"));
    assert!(wheels.contains("python/tests"));
    assert!(wheels.contains("publish:\n"));
    let pyproject = read("python/pyproject.toml");
    let py = package_name("python/pyproject.toml");
    assert!(pyproject.contains(&format!("name = \"{py}\"")));
    assert!(wheels.contains(&format!("python-package: {py}\n")));

    let release = workflow("c-release.yml");
    assert!(release.contains(&format!("LIB_CAPI_PACKAGE: {capi}\n")));
    assert!(release.contains(&format!("LIB_CAPI_FILE: {}\n", capi.replace('-', "_"))));
    assert!(release.contains("LIB_HEADER: ricemath_edl.h\n"));
    assert!(!release.contains("roots"));
}

#[test]
fn triggers_and_permissions() {
    for name in ["release-ci.yml", "wheels.yml"] {
        let t = workflow(name);
        let tag = if name == "wheels.yml" { "py-v*" } else { "v*" };
        assert!(t.contains(&format!("tags: ['{tag}']")), "{name}");
        assert!(t.contains("workflow_dispatch:"), "{name}");
        assert!(t.contains("permissions:\n  contents: read\n"), "{name}");
    }
    assert!(workflow("release-ci.yml").contains("name: release-ci\n"));
    assert!(workflow("release-ci.yml").contains("uses: ./.github/workflows/platform-tests.yml"));
    assert!(workflow("wheels.yml").contains("uses: ./.github/workflows/platform-wheels.yml"));
}

#[test]
fn only_a_tag_publishes_a_c_archive() {
    let t = workflow("c-release.yml");
    assert!(t.contains("github.event_name == 'push' && (startsWith(github.ref, 'refs/tags/v')"));
}

/// The text of the job `gate` in ci.yml: from its header line to the end of the file, since it is
/// the only job of that file.
fn gate_job() -> String {
    let text = workflow("ci.yml");
    let start = text
        .find("\n  gate:\n")
        .unwrap_or_else(|| panic!("ci.yml has no job gate"));
    text[start..].to_string()
}

#[test]
fn gate_job_runs_only_for_a_public_repository() {
    let job = gate_job();
    let conditions: Vec<&str> = job
        .lines()
        .filter(|l| l.trim_start().starts_with("if:"))
        .collect();
    assert_eq!(
        conditions,
        vec!["    if: ${{ !github.event.repository.private }}"],
        "the gate job must have exactly this one condition"
    );
    let line = job
        .lines()
        .position(|l| l == "    if: ${{ !github.event.repository.private }}")
        .unwrap_or_else(|| panic!("condition missing"));
    let runs_on = job
        .lines()
        .position(|l| l.starts_with("    runs-on:"))
        .unwrap_or_else(|| panic!("no runs-on"));
    assert!(line < runs_on, "the condition must sit above runs-on");
}

#[test]
fn no_step_of_the_gate_job_hides_a_failure() {
    let job = gate_job();
    assert!(
        !job.contains("continue-on-error"),
        "gate job hides a failure"
    );
    assert!(!job.contains("|| true"), "gate job hides a failure");
    for line in job.lines() {
        let t = line.trim_start();
        assert!(
            !t.starts_with("if:") || line == "    if: ${{ !github.event.repository.private }}",
            "step condition found: {line}"
        );
    }
}

#[test]
fn gate_job_uses_the_shared_image_and_fetches_before_the_gate() {
    let text = workflow("ci.yml");
    assert!(text.contains("permissions:\n  contents: read\n"));
    assert!(text.contains("runs-on: ubuntu-24.04\n"));
    assert!(text.contains("image: ghcr.io/ricemath/ricemath-gate@sha256:228e761ebd0252ddda32759ecacd9cf058e94b2e3def95fdd3ce17352bf61bed\n"));
    assert!(text.contains("actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1"));
    assert!(text.contains("fetch-depth: 0\n"));
    let setup = text
        .find("run: bash .github/workflows/gate-setup.sh")
        .unwrap_or_else(|| panic!("gate setup step missing"));
    let gate = text
        .find("run: tools/gate.sh")
        .unwrap_or_else(|| panic!("gate step missing"));
    assert!(setup < gate, "gate setup must run before tools/gate.sh");
}

#[test]
fn gate_setup_fetches_every_tracked_cargo_lockfile() {
    let setup = read(".github/workflows/gate-setup.sh");
    assert!(setup.contains("git ls-files '*Cargo.lock'"));
    assert!(setup.contains("cargo fetch --locked --manifest-path \"$folder/Cargo.toml\""));
    assert!(setup.contains("folder=$(dirname \"$lock\")"));
}

/// The text of the job `publish` in wheels.yml: from its header line to the end of the file.
fn publish_job() -> String {
    let text = workflow("wheels.yml");
    let start = text
        .find("\n  publish:\n")
        .unwrap_or_else(|| panic!("wheels.yml has no job publish"));
    text[start..].to_string()
}

#[test]
fn publish_job_needs_the_wheels_and_runs_only_for_a_py_tag() {
    let job = publish_job();
    assert!(job.contains("    needs: platform-wheels\n"));
    assert!(job.contains("    if: startsWith(github.ref, 'refs/tags/py-v')\n"));
    assert!(job.contains("    environment: pypi\n"));
    assert!(!job.contains("github.event_name == 'workflow_dispatch'"));
}

#[test]
fn only_the_publish_job_has_id_token_write() {
    let text = workflow("wheels.yml");
    let count = text.matches("id-token: write").count();
    assert_eq!(count, 1, "wheels.yml must grant id-token: write once");
    assert!(publish_job().contains("id-token: write"));
    for name in [
        "ci.yml",
        "platform-wheels.yml",
        "platform-tests.yml",
        "release-ci.yml",
    ] {
        assert!(!workflow(name).contains("id-token: write"), "{name}");
    }
}

#[test]
fn publish_job_checks_each_wheel_against_the_tag_version() {
    let job = publish_job();
    assert!(job.contains("pattern: wheels-*\n"));
    assert!(job.contains("merge-multiple: true"));
    assert!(job.contains("packages-dir: dist"));
    assert!(job.contains("pyrmathedl-\"${GITHUB_REF_NAME#py-v}\"-*"));
}

#[test]
fn version_check_fails_on_a_wheel_of_another_version() {
    if !available("sh") {
        return;
    }
    let dir = std::env::temp_dir().join(format!("edl-wheel-check-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(dir.join("dist")).unwrap();
    fs::write(dir.join("dist/pyrmathedl-0.1.0-py3-none-any.whl"), b"").unwrap();
    fs::write(dir.join("dist/pyrmathedl-0.2.0-py3-none-any.whl"), b"").unwrap();
    let script = "test -n \"$(ls dist/*.whl)\"\nfor f in dist/*.whl; do case \"$(basename \"$f\")\" in pyrmathedl-\"${GITHUB_REF_NAME#py-v}\"-*) ;; *) echo \"wrong file: $f\"; exit 1;; esac; done\n";
    let run = |tag: &str| {
        std::process::Command::new("sh")
            .arg("-c")
            .arg(script)
            .current_dir(&dir)
            .env("GITHUB_REF_NAME", tag)
            .status()
            .unwrap()
    };
    assert!(
        !run("py-v0.1.0").success(),
        "a 0.2.0 wheel must fail a 0.1.0 tag"
    );
    fs::remove_file(dir.join("dist/pyrmathedl-0.2.0-py3-none-any.whl")).unwrap();
    assert!(run("py-v0.1.0").success(), "matching wheels must pass");
    let _ = fs::remove_dir_all(&dir);
}

/// False, after a SKIP line, when `program` cannot be started. The gate sets `RICEMATH_REPO_TESTS=1`,
/// and then a missing program is a failure.
fn available(program: &str) -> bool {
    match std::process::Command::new(program)
        .arg("--version")
        .output()
    {
        Ok(_) => true,
        Err(error) => {
            let repo = std::env::var("RICEMATH_REPO_TESTS").is_ok_and(|v| v == "1");
            assert!(!repo, "{program} cannot start: {error}");
            let _ = std::io::Write::write_fmt(
                &mut std::io::stdout(),
                format_args!("SKIP: {program} cannot start: {error}\n"),
            );
            false
        }
    }
}
