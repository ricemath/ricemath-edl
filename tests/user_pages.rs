//! The page check fails for a page without the footer and names the page.
use std::fs;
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

fn run_check(root: &std::path::Path) -> (bool, String) {
    let out = Command::new("python3")
        .arg("-I")
        .arg(root.join("tools/check_pages.py"))
        .output()
        .expect("python3 runs");
    let text =
        String::from_utf8_lossy(&out.stderr).into_owned() + &String::from_utf8_lossy(&out.stdout);
    (out.status.success(), text)
}

#[test]
fn check_fails_for_page_without_footer() {
    if !available("python3") {
        return;
    }
    let root = std::env::temp_dir().join(format!("edl-pages-{}", std::process::id()));
    fs::create_dir_all(root.join("tools")).unwrap();
    fs::create_dir_all(root.join("docs/pages")).unwrap();
    let script = concat!(env!("CARGO_MANIFEST_DIR"), "/tools/check_pages.py");
    fs::copy(script, root.join("tools/check_pages.py")).unwrap();
    fs::write(root.join("README.md"), "# x\n\n## Release notes\n").unwrap();
    fs::write(root.join("docs/pages/functions.md"), "# f\n").unwrap();
    fs::write(root.join("docs/pages/under-construction.md"), "# u\n").unwrap();
    let (ok, text) = run_check(&root);
    fs::remove_dir_all(&root).ok();
    assert!(!ok, "check must fail");
    assert!(
        text.contains("README.md: missing: justanyone.com"),
        "{text}"
    );
}

#[test]
fn check_passes_for_the_repository() {
    if !available("python3") {
        return;
    }
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let (ok, text) = run_check(root);
    assert!(ok, "{text}");
    assert!(text.contains("user pages: ok"), "{text}");
}

#[test]
fn readme_has_the_user_sections() {
    let text = fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/README.md")).unwrap();
    assert!(text.starts_with("# ricemath-edl\n"));
    for h in [
        "## Install",
        "## Quick start",
        "## Functions",
        "## Release notes",
    ] {
        assert!(text.contains(h), "{h}");
    }
}

#[test]
fn preparation_page_checks_have_a_self_test() {
    if !available("python3") {
        return;
    }
    let out = Command::new("python3")
        .args(["-I", "tools/check_pages.py", "--self-test"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("page checker self-test runs");
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(String::from_utf8_lossy(&out.stdout).contains("user pages self-test: ok"));
}

#[test]
fn preparation_pages_name_the_available_interface() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    for (folder, language, link) in [
        ("kotlin", "Kotlin", "../java/README.md"),
        ("php", "PHP", "../docs/c-api.md"),
        ("swift", "Swift", "../docs/c-api.md"),
        ("vb", "Visual Basic", "../csharp/README.md"),
    ] {
        let text = fs::read_to_string(root.join(folder).join("README.md"))
            .expect("preparation page exists");
        // Completed pages are checked by the full rules in tools/check_pages.py.
        if !text.contains("\n<!-- package: in preparation -->\n") {
            continue;
        }
        assert!(text.contains(&format!("The {language} package is in preparation.")));
        assert!(text.contains(link), "{folder}");
        assert!(text.contains("## Release notes\n\nNo release yet."));
        assert!(text.trim_end().ends_with("<!-- user-page -->"));
    }
}

#[test]
fn preparation_gate_steps_continue_without_package_scripts() {
    if !available("bash") {
        return;
    }
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let gate = fs::read_to_string(root.join("tools/gate.sh")).expect("gate exists");
    let (_, tail) = gate
        .split_once("# Kotlin package tests")
        .expect("preparation steps follow the page checks");
    let tail = format!("step() {{ printf '\\n== %s\\n' \"$1\"; }}\n{tail}");
    let out = Command::new("bash")
        .args(["-eu", "-c", &tail])
        .current_dir(root.join("target"))
        .output()
        .expect("preparation gate steps run");
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let text = String::from_utf8_lossy(&out.stdout);
    for language in ["Kotlin", "PHP", "Swift", "Visual Basic"] {
        assert!(text.contains(&format!("{language}: no ")), "{text}");
    }
    assert_eq!(text.lines().last(), Some("GATE GREEN"));
}

#[test]
fn user_pages_have_no_stale_preparation_links() {
    if !available("git") {
        return;
    }
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let out = Command::new("git")
        .args(["grep", "-l", "-F", "<!-- user-page -->", "--", "*.md"])
        .current_dir(root)
        .output()
        .expect("tracked user pages can be listed");
    assert!(out.status.success());
    for page in String::from_utf8(out.stdout)
        .expect("page paths are UTF-8")
        .lines()
    {
        let text = fs::read_to_string(root.join(page)).expect("user page exists");
        for language in ["Kotlin", "PHP", "Swift", "Visual Basic"] {
            assert!(
                !text.contains(&format!("{language} (under construction)")),
                "{page}"
            );
        }
    }
}

// Keep this contract in the repository-only target: Rust packages omit docs/ and python/.
#[test]
fn catalogue_sources_resolve_and_forms_match_the_package() {
    assistant_python(&[
        "-c",
        r"
import ast
import json
import tomllib
from pathlib import Path

root = Path.cwd()
data = json.loads((root / 'docs/assistant/functions.json').read_text())
module = ast.parse((root / 'python/pyrmathedl/functions.py').read_text())
functions = {node.name for node in module.body if isinstance(node, ast.FunctionDef)}
plain = {name for name in functions if not name.endswith('_batch')}
catalogue = {entry['function'] for entry in data['functions']}
assert plain <= catalogue, ('missing assistant entries', sorted(plain - catalogue))
works = {}
for part in sorted((root / 'docs/bibliography/works.d').glob('*.toml')):
    works.update(tomllib.loads(part.read_text()))
for entry in data['functions']:
    source = entry['source']
    assert source in {'derivation', 'definition'} or source in works, (entry['function'], source)
    expected = [entry['function'] + suffix for suffix in
                ('_u', '_propagate', '_f32', '_batch', '_exact')
                if entry['function'] + suffix in functions]
    assert entry['forms'] == expected, (entry['function'], expected)
print('assistant metadata: sources and forms match')
",
    ]);
}

fn assistant_python(arguments: &[&str]) {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let result = Command::new("python3")
        .args(arguments)
        .current_dir(root)
        .env("PYTHONPATH", root.join("python"))
        .output()
        .expect("python3 runs the assistant contract");
    assert!(
        result.status.success(),
        "{}{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
}
