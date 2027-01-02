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
    assert!(
        output.status.success(),
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(String::from_utf8_lossy(&output.stdout).contains("self-test: passed"));
}

#[test]
fn missing_library_fails_with_replay_seed() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("tools/parts.py").exists() {
        return;
    }
    let output = Command::new("python3")
        .args([
            "-I",
            "tools/random_check.py",
            "--library",
            "tests/no-such-random-check-library.so",
        ])
        .env("RICEMATH_RANDOM_SEED", "17")
        .current_dir(root)
        .output()
        .expect("python3 is required for the random checker");
    assert_eq!(output.status.code(), Some(1));
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.starts_with("random check: seed 17\n"));
    assert!(stdout.contains("repeat with RICEMATH_RANDOM_SEED=17"));
}

#[cfg(unix)]
#[test]
fn missing_python_fails_gate_step() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("tools/parts.py").exists() {
        return;
    }
    let output = Command::new("/bin/sh")
        .args(["-ec", "step() { :; }; . ./tools/gate.d/40-random-inputs.sh"])
        .env("PATH", "")
        .current_dir(root)
        .output()
        .expect("the gate requires a POSIX shell");
    assert_eq!(output.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&output.stderr).contains("required tool missing: python3"));
}

#[cfg(unix)]
#[test]
fn empty_table_fails_gate_step() {
    use std::fs;
    use std::os::unix::fs::PermissionsExt;

    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("tools/parts.py").exists() {
        return;
    }
    let python = Command::new("python3")
        .args(["-I", "-c", "import sys; print(sys.executable)"])
        .output()
        .expect("python3 is required for the random checker");
    assert!(python.status.success());
    let executable = String::from_utf8(python.stdout).expect("Python executable path is UTF-8");
    let directory = root
        .join("target")
        .join(format!("random-check-test-{}", std::process::id()));
    fs::create_dir_all(&directory).expect("create stand-in directory");
    let stand_in = directory.join("python3");
    // The stand-in replaces only generation; table validation uses the real Python.
    fs::write(&stand_in, "#!/bin/sh\ncase \"$3\" in\n--self-test) exit 0 ;;\n--table) printf '# seed 0\\n' > \"$4\" ;;\n*) exec \"$RANDOM_CHECK_REAL_PYTHON\" \"$@\" ;;\nesac\n")
        .expect("write stand-in executable");
    fs::set_permissions(&stand_in, fs::Permissions::from_mode(0o755))
        .expect("make stand-in executable");
    let path = std::env::var_os("PATH").expect("the test needs the standard tools on PATH");
    let search = std::env::join_paths(
        core::iter::once(directory.clone()).chain(std::env::split_paths(&path)),
    )
    .expect("join the stand-in PATH");
    let output = Command::new("/bin/sh")
        .args(["-ec", "step() { :; }; . ./tools/gate.d/40-random-inputs.sh"])
        .env("PATH", search)
        .env("RANDOM_CHECK_REAL_PYTHON", executable.trim())
        .current_dir(root)
        .output()
        .expect("the gate requires a POSIX shell");
    fs::remove_file(&stand_in).expect("remove stand-in executable");
    fs::remove_dir(&directory).expect("remove stand-in directory");
    assert_eq!(output.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&output.stderr).contains("table has no case"));
}

#[test]
fn every_excluded_header_export_has_a_reason() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("tools/parts.py").exists() {
        return;
    }
    let output = Command::new("python3")
        .args(["-I", "tools/random_check.py", "--list-not-drawn"])
        .current_dir(root)
        .output()
        .expect("python3 is required for the random checker");
    assert!(output.status.success());
    let listed = std::fs::read(root.join("tools/random_inputs.d/not-drawn.tsv"))
        .expect("every excluded function needs a maintained reason");
    assert_eq!(output.stdout, listed);
}

#[test]
fn wrong_stand_in_result_exits_one_with_full_diagnostic() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("tools/parts.py").exists() {
        return;
    }
    let output = Command::new("python3")
        .args(["-I", "tools/random_check.py", "--self-test-fault"])
        .current_dir(root)
        .output()
        .expect("python3 is required for the random checker");
    assert_eq!(output.status.code(), Some(1));
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.starts_with("random check: seed 17\n"));
    for field in [
        "test_f32",
        "inputs=",
        "actual=",
        "expected=",
        "difference=",
        "limit=",
        "repeat with RICEMATH_RANDOM_SEED=17",
    ] {
        assert!(stdout.contains(field), "missing diagnostic field: {field}");
    }
}

#[test]
fn reference_mode_without_mpmath_fails_and_does_not_skip() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("tools/parts.py").exists() {
        return;
    }
    // -S leaves out site-packages, so mpmath cannot be found.
    let output = Command::new("python3")
        .args(["-I", "-S", "tools/random_check.py", "--reference"])
        .current_dir(root)
        .output()
        .expect("python3 is required for the random checker");
    assert_eq!(output.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&output.stdout).contains("MISSING TOOL: mpmath"));
}

#[test]
fn reference_lists_hold_none_lines_and_programs_import_without_writing() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("tools/parts.py").exists() {
        return;
    }
    let settings = std::fs::read_to_string(root.join("tools/random_reference.d/settings.tsv"))
        .expect("settings list");
    assert!(
        settings
            .lines()
            .skip(1)
            .all(|line| line.split('\t').nth(1) == Some("none"))
    );
    // Loading the lists imports each program; a wrong `none` or callable line fails here.
    let script = "import importlib.util as u,sys; s=u.spec_from_file_location('rc','tools/random_check.py');\
m=u.module_from_spec(s); sys.modules['rc']=m; s.loader.exec_module(m);\
import pathlib; r=m.load_references(pathlib.Path('.')); assert len(r) >= 24";
    let output = Command::new("python3")
        .args(["-I", "-c", script])
        .current_dir(root)
        .output()
        .expect("python3 is required for the random checker");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}
