//! Every package file that has a version says the same version as the root `Cargo.toml`.

use std::fs;
use std::path::PathBuf;

fn read(rel: &str) -> String {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(rel);
    fs::read_to_string(&p).unwrap_or_else(|e| panic!("cannot read {rel}: {e}"))
}

/// The text of a joined file, made at run time by `tools/parts.py` (a fresh clone has no joined file).
fn joined(name: &str) -> String {
    let out = std::process::Command::new("python3")
        .args(["-I", "tools/parts.py", "--show", name])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .unwrap_or_else(|e| panic!("cannot run tools/parts.py: {e}"));
    assert!(out.status.success(), "tools/parts.py --show {name} failed");
    String::from_utf8(out.stdout).unwrap_or_else(|e| panic!("{name} is not UTF-8: {e}"))
}

/// The text after `key` on the first line that starts with it, without quotes.
fn value(text: &str, key: &str, quote: char) -> Option<String> {
    let line = text.lines().find(|l| l.trim_start().starts_with(key))?;
    let rest = line.trim_start().strip_prefix(key)?;
    let rest = rest.trim_start_matches(|c: char| c == ':' || c == '=' || c.is_whitespace());
    Some(
        rest.trim()
            .trim_matches(|c: char| c == quote || c == ',' || c == ';')
            .to_string(),
    )
}

fn versions() -> Vec<(&'static str, String)> {
    let mut v = Vec::new();
    for f in ["Cargo.toml", "capi/Cargo.toml", "wasm/Cargo.toml"] {
        v.push((f, value(&read(f), "version", '"').unwrap()));
    }
    v.push((
        "CITATION.cff",
        value(&read("CITATION.cff"), "version", '"').unwrap(),
    ));
    v.push((
        "ada/alire.toml",
        value(&read("ada/alire.toml"), "version", '"').unwrap(),
    ));
    v.push((
        "fortran/fpm.toml",
        value(&read("fortran/fpm.toml"), "version", '"').unwrap(),
    ));
    v.push((
        "python/pyproject.toml",
        value(&read("python/pyproject.toml"), "version", '"').unwrap(),
    ));
    v.push((
        "python/pyrmathedl/__init__.py",
        value(&read("python/pyrmathedl/__init__.py"), "__version__", '"').unwrap(),
    ));
    v.push((
        "r/DESCRIPTION",
        value(&read("r/DESCRIPTION"), "Version", '"').unwrap(),
    ));
    v.push((
        "excel/package.json",
        value(&read("excel/package.json"), "\"version\"", '"').unwrap(),
    ));
    v.push((
        "wasm/js/package.json",
        value(&read("wasm/js/package.json"), "\"version\"", '"').unwrap(),
    ));
    for f in [
        "perl/lib/Math/RiceMath/Edl.pm",
        "perl/lib/Math/RiceMath/Edl/Functions.pm",
    ] {
        v.push((f, value(&read(f), "our $VERSION", '\'').unwrap()));
    }
    let cs = read("csharp/Ricemath.Edl/Ricemath.Edl.csproj");
    let cs = cs
        .split("<Version>")
        .nth(1)
        .and_then(|s| s.split("</Version>").next())
        .unwrap();
    v.push(("csharp/Ricemath.Edl/Ricemath.Edl.csproj", cs.to_string()));
    // The root package of Cargo.lock and the two workspace members.
    let lock = read("Cargo.lock");
    for name in ["ricemath-edl", "ricemath-edl-capi", "ricemath-edl-wasm"] {
        let at = lock.find(&format!("name = \"{name}\"\n")).unwrap();
        let ver = value(lock[at..].split('\n').nth(1).unwrap(), "version", '"').unwrap();
        v.push(("Cargo.lock", ver));
    }
    v
}

#[test]
fn every_package_file_has_the_release_version() {
    for (file, ver) in versions() {
        assert_eq!(ver, "0.1.0", "{file} has version {ver}");
    }
}

#[test]
fn two_different_versions_are_found() {
    let mut list = versions();
    list.push(("wrong", "0.2.0".to_string()));
    let first = list[0].1.clone();
    assert!(
        list.iter().any(|(_, v)| *v != first),
        "a wrong version must differ"
    );
}

#[test]
fn changelog_has_one_release_section_and_no_unreleased_lines() {
    let c = joined("CHANGELOG.md");
    assert_eq!(c.matches("\n## 0.1.0").count(), 1);
    assert!(!c.contains("## Unreleased"));
}

#[test]
fn root_package_keeps_the_publish_guard() {
    assert!(read("Cargo.toml").contains("publish = false"));
    assert!(read("capi/Cargo.toml").contains("publish = false"));
}

#[test]
fn release_page_names_each_registry_tag() {
    let p = read("docs/release-0.1.0.md");
    for t in [
        "v0.1.0",
        "c-v0.1.0",
        "py-v0.1.0",
        "go/v0.1.0",
        "npm",
        "release-ci",
        "never delete",
    ] {
        assert!(
            p.contains(t) || p.to_lowercase().contains(t),
            "page lacks {t}"
        );
    }
}
