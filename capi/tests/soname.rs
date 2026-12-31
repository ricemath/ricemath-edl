//! The Linux shared library carries the SONAME lib<name>.so, and a program linked with its full
//! path records only the short name in its NEEDED list.
#![cfg(target_os = "linux")]

use core::error::Error;
use std::path::{Path, PathBuf};
use std::process::Command;

/// False, after a SKIP line, when `program` cannot be started. The gate sets `RICEMATH_REPO_TESTS=1`,
/// and then a missing program is a failure.
fn available(program: &str) -> bool {
    match Command::new(program).arg("--version").output() {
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

const SHORT_NAME: &str = "libricemath_edl_capi.so";

fn manifest_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn target_dir() -> PathBuf {
    std::env::var_os("CARGO_TARGET_DIR")
        .map_or_else(|| manifest_dir().join("..").join("target"), PathBuf::from)
}

/// The target triple of an emulated job, or None. The emulated jobs set `RICEMATH_TEST_TARGET`.
fn triple() -> Option<String> {
    std::env::var("RICEMATH_TEST_TARGET")
        .ok()
        .filter(|value| !value.is_empty())
}

/// True for a system that is not the one of the build machine: Alpine (musl) or an emulated target.
fn foreign_system() -> bool {
    cfg!(target_env = "musl") || triple().is_some()
}

fn say(line: &str) {
    let _ = std::io::Write::write_fmt(&mut std::io::stdout(), format_args!("{line}\n"));
}

/// The folders of the search, in order: the target folder and the folder of the target triple,
/// each with the debug folder and then the release folder.
fn candidates() -> Vec<PathBuf> {
    let base = target_dir();
    let mut dirs = Vec::new();
    for profile in ["debug", "release"] {
        dirs.push(base.join(profile));
        if let Some(triple) = triple() {
            dirs.push(base.join(triple).join(profile));
        }
    }
    dirs
}

fn find_existing() -> Option<PathBuf> {
    candidates()
        .into_iter()
        .map(|dir| dir.join(SHORT_NAME))
        .find(|path| path.exists())
}

/// The shared library. When it is missing on the build machine, cargo builds the debug library.
/// On a foreign system a missing library prints one SKIP line and gives None.
fn shared_library() -> Result<Option<PathBuf>, Box<dyn Error>> {
    if let Some(path) = find_existing() {
        return Ok(Some(path));
    }
    if foreign_system() {
        say("SKIP: no shared library on this system; the soname test is not run");
        return Ok(None);
    }
    let status = Command::new(env!("CARGO"))
        .args([
            "build",
            "--offline",
            "--locked",
            "-j",
            "2",
            "-p",
            "ricemath-edl-capi",
        ])
        .status()?;
    if !status.success() {
        return Err("cargo build of ricemath-edl-capi failed".into());
    }
    match find_existing() {
        Some(path) => Ok(Some(path)),
        None => Err("no shared library after cargo build of ricemath-edl-capi".into()),
    }
}

fn dynamic_section(path: &Path) -> Result<String, Box<dyn Error>> {
    let output = Command::new("readelf").arg("-d").arg(path).output()?;
    if !output.status.success() {
        return Err(format!("readelf -d failed on {}", path.display()).into());
    }
    Ok(String::from_utf8(output.stdout)?)
}

fn soname(dynamic: &str) -> Option<String> {
    dynamic.lines().find_map(|line| {
        let start = line.find("Library soname: [")? + "Library soname: [".len();
        let rest = line.get(start..)?;
        let end = rest.find(']')?;
        rest.get(..end).map(str::to_owned)
    })
}

fn needed(dynamic: &str) -> Vec<String> {
    dynamic
        .lines()
        .filter(|line| line.contains("(NEEDED)"))
        .filter_map(|line| {
            let start = line.find('[')? + 1;
            let end = line.rfind(']')?;
            line.get(start..end).map(str::to_owned)
        })
        .collect()
}

#[test]
fn shared_library_has_short_soname() -> Result<(), Box<dyn Error>> {
    if !available("readelf") {
        return Ok(());
    }
    let Some(library) = shared_library()? else {
        return Ok(());
    };
    let dynamic = dynamic_section(&library)?;
    assert_eq!(soname(&dynamic).as_deref(), Some(SHORT_NAME));
    Ok(())
}

#[test]
fn program_linked_by_full_path_needs_short_name_only() -> Result<(), Box<dyn Error>> {
    if !available("cc") || !available("readelf") {
        return Ok(());
    }
    let Some(library) = shared_library()? else {
        return Ok(());
    };
    let out_dir = target_dir().join("soname-test");
    std::fs::create_dir_all(&out_dir)?;
    let program = out_dir.join("smoke-by-full-path");
    let status = Command::new("cc")
        .args(["-std=c99", "-Wall", "-Wextra", "-Werror", "-pedantic", "-I"])
        .arg(manifest_dir().join("include"))
        .arg(manifest_dir().join("tests").join("smoke.c"))
        .arg(&library)
        .args(["-lm", "-ldl", "-lpthread", "-o"])
        .arg(&program)
        .status()?;
    if !status.success() {
        return Err("cc failed to link the program with the full path".into());
    }
    let dynamic = dynamic_section(&program)?;
    let needed = needed(&dynamic);
    assert!(
        needed.iter().any(|name| name == SHORT_NAME),
        "NEEDED is {needed:?}"
    );
    assert!(
        needed.iter().all(|name| !name.contains('/')),
        "NEEDED is {needed:?}"
    );
    Ok(())
}
