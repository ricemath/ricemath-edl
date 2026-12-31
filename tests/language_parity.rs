//! Given/When/Then regressions for independent language gap registers.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

struct Tree(PathBuf);

impl Drop for Tree {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}

fn tree(name: &str) -> Option<Tree> {
    let source = Path::new(env!("CARGO_MANIFEST_DIR"));
    let tool = source.join("tools/check_language_functions.py");
    if !tool.is_file() {
        assert!(!source.join(".git").exists(), "checker missing in checkout");
        return None;
    }
    let root = std::env::temp_dir().join(format!("edl_gaps_{name}_{}", std::process::id()));
    fs::create_dir_all(root.join("tools")).unwrap();
    fs::copy(tool, root.join("tools/check_language_functions.py")).unwrap();
    let generated = Command::new("python3")
        .arg("-I")
        .arg(source.join("tools/oracle/language_gaps.py"))
        .arg(&root)
        .output()
        .unwrap();
    assert!(generated.status.success(), "{}", output(&generated));
    Some(Tree(root))
}

fn output(out: &Output) -> String {
    String::from_utf8_lossy(&[out.stdout.as_slice(), out.stderr.as_slice()].concat()).into_owned()
}

fn run(root: &Path, args: &[&str]) -> Output {
    Command::new("python3")
        .args(["-I", "tools/check_language_functions.py"])
        .args(args)
        .current_dir(root)
        .output()
        .unwrap()
}

fn good(root: &Path, args: &[&str]) {
    let out = run(root, args);
    assert!(out.status.success(), "{}", output(&out));
}

fn gap(root: &Path, language: &str) -> PathBuf {
    root.join(format!("tools/language_gaps/{language}.txt"))
}

fn finish_first(root: &Path, language: &str) -> String {
    let text = fs::read_to_string(gap(root, language)).unwrap();
    let name = text.lines().find(|line| !line.starts_with('#')).unwrap();
    let suffix = if language == "go" { "go" } else { "java" };
    fs::write(root.join(format!("{language}/api.{suffix}")), name).unwrap();
    name.to_owned()
}

#[test]
fn same_function_has_independent_sorted_language_files() {
    // Given two languages without the generated C functions, when writing gaps,
    // then each language gets its own sorted register of those same functions.
    let Some(Tree(ref root)) = tree("split") else {
        return;
    };
    good(root, &["--write"]);
    let go = fs::read_to_string(gap(root, "go")).unwrap();
    assert_eq!(go, fs::read_to_string(gap(root, "java")).unwrap());
    assert_eq!(
        go.lines().next().unwrap(),
        "# Functions of the C header that this language does not have yet. Write them; add no line."
    );
    let names: Vec<_> = go.lines().skip(1).collect();
    let mut sorted = names.clone();
    sorted.sort_unstable();
    assert_eq!(names, sorted);
    assert_eq!(names.len(), 2);
    assert!(!root.join("tools/language_gaps.txt").exists());
}

#[test]
fn completed_gap_is_reported_and_only_its_language_file_changes() {
    // Given a completed function, when checking then it is reported; when writing
    // then its language loses the gap and the other file keeps its bytes and modification time.
    let Some(Tree(ref root)) = tree("completed") else {
        return;
    };
    good(root, &["--write"]);
    let other = gap(root, "java");
    let bytes = fs::read(&other).unwrap();
    let modified = fs::metadata(&other).unwrap().modified().unwrap();
    let name = finish_first(root, "go");
    let checked = run(root, &[]);
    assert!(!checked.status.success());
    assert!(output(&checked).contains(&format!("go: {name} is there: run --write")));
    good(root, &["--write"]);
    assert!(!fs::read_to_string(gap(root, "go")).unwrap().contains(&name));
    assert_eq!(fs::read(&other).unwrap(), bytes);
    assert_eq!(fs::metadata(&other).unwrap().modified().unwrap(), modified);
}

#[test]
fn write_never_adds_a_gap_or_recreates_a_language_file() {
    // Given recorded gaps, when a source loses a function after completion,
    // then --write reports the new gap without adding a line or a file.
    let Some(Tree(ref root)) = tree("monotone") else {
        return;
    };
    good(root, &["--write"]);
    let all = fs::read_to_string(gap(root, "go")).unwrap();
    finish_first(root, "go");
    good(root, &["--write"]);
    let shortened = fs::read(gap(root, "go")).unwrap();
    fs::write(root.join("go/api.go"), "").unwrap();
    let out = run(root, &["--write"]);
    assert!(!out.status.success() && output(&out).contains("is absent"));
    assert_eq!(fs::read(gap(root, "go")).unwrap(), shortened);
    fs::write(root.join("go/api.go"), all).unwrap();
    good(root, &["--write"]);
    assert!(!gap(root, "go").exists());
    fs::write(root.join("go/api.go"), "").unwrap();
    let out = run(root, &["--write"]);
    assert!(!out.status.success() && output(&out).contains("is absent"));
    assert!(!gap(root, "go").exists());
}

#[test]
fn wrong_language_filename_is_an_error_even_when_writing() {
    // Given an unrecognised filename, when checking or writing then it is rejected.
    let Some(Tree(ref root)) = tree("filename") else {
        return;
    };
    good(root, &["--write"]);
    fs::copy(gap(root, "go"), gap(root, "unknown")).unwrap();
    for args in [&[][..], &["--write"][..]] {
        let out = run(root, args);
        assert!(!out.status.success() && output(&out).contains("unknown.txt"));
    }
}

#[test]
fn legacy_file_is_an_error_with_both_recovery_commands() {
    // Given the old shared file, when checking or writing then both recovery
    // commands are printed and no register is changed.
    let Some(Tree(ref root)) = tree("legacy") else {
        return;
    };
    good(root, &["--write"]);
    let before = fs::read(gap(root, "go")).unwrap();
    fs::copy(gap(root, "go"), root.join("tools/language_gaps.txt")).unwrap();
    for args in [&[][..], &["--write"][..]] {
        let out = run(root, args);
        let text = output(&out);
        assert!(!out.status.success(), "{text}");
        assert!(text.contains("git rm tools/language_gaps.txt"), "{text}");
        assert!(text.contains("python3 -I tools/check_language_functions.py --write"));
    }
    assert_eq!(fs::read(gap(root, "go")).unwrap(), before);
}

fn git(root: &Path, args: &[&str]) {
    let out = Command::new("git")
        .args([
            "-c",
            "user.name=Coverage test",
            "-c",
            "user.email=coverage@example.invalid",
        ])
        .args([
            "-c",
            "commit.gpgsign=false",
            "-c",
            "core.hooksPath=/dev/null",
        ])
        .args(args)
        .current_dir(root)
        .output()
        .unwrap();
    assert!(out.status.success(), "{}", output(&out));
}

#[test]
fn different_languages_finish_same_function_and_merge_without_conflict() {
    // Given two branches completing the same generated function in different
    // languages, when Git merges them then both removals survive with no conflict.
    if Command::new("git").arg("--version").output().is_err() {
        return;
    }
    let Some(Tree(ref root)) = tree("merge") else {
        return;
    };
    good(root, &["--write"]);
    git(root, &["init", "-q"]);
    git(root, &["add", "."]);
    git(root, &["commit", "-qm", "Initial generated tree"]);
    git(root, &["checkout", "-qb", "language-one"]);
    let first = finish_first(root, "go");
    good(root, &["--write"]);
    git(root, &["add", "."]);
    git(root, &["commit", "-qm", "Complete first language"]);
    git(root, &["checkout", "-qb", "language-two", "HEAD~1"]);
    assert_eq!(finish_first(root, "java"), first);
    good(root, &["--write"]);
    git(root, &["add", "."]);
    git(root, &["commit", "-qm", "Complete second language"]);
    git(root, &["merge", "--no-edit", "language-one"]);
    for language in ["go", "java"] {
        assert!(
            !fs::read_to_string(gap(root, language))
                .unwrap()
                .contains(&first)
        );
    }
    good(root, &[]);
}

#[test]
fn empty_files_are_removed_without_seeding_an_existing_folder() {
    // Given an empty register folder and an empty language file, when writing
    // then the file is removed and unrecorded missing functions still fail.
    let Some(Tree(ref root)) = tree("empty") else {
        return;
    };
    fs::create_dir_all(root.join("tools/language_gaps")).unwrap();
    fs::write(gap(root, "go"), "").unwrap();
    let out = run(root, &["--write"]);
    assert!(!out.status.success() && output(&out).contains("is absent"));
    assert!(!gap(root, "go").exists());
    assert!(!gap(root, "java").exists());
}

#[test]
fn exception_checks_stay_strict() {
    // Given an exception with no reason or an unnecessary exception, when
    // checking then the existing diagnostic remains an error.
    let Some(Tree(ref root)) = tree("exceptions") else {
        return;
    };
    good(root, &["--write"]);
    let name = finish_first(root, "go");
    good(root, &["--write"]);
    fs::create_dir_all(root.join("docs")).unwrap();
    for (reason, diagnostic) in [
        ("later", "this is no reason"),
        (
            "The interface uses a different representation",
            "the exception is not necessary",
        ),
    ] {
        fs::write(
            root.join("docs/language-coverage.md"),
            format!("| go | {name} | {reason} |\n"),
        )
        .unwrap();
        let out = run(root, &[]);
        assert!(!out.status.success() && output(&out).contains(diagnostic));
    }
}

#[test]
fn conflict_guidance_names_the_base_and_regeneration_command() {
    // Given the repository instructions, when reading the conflict guidance
    // then both instruction pages require the base and the same regeneration command.
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("AGENTS.md").exists() {
        assert!(
            !root.join(".git").exists(),
            "instructions missing in checkout"
        );
        return;
    }
    for file in ["AGENTS.md", "docs/language-coverage.md"] {
        let text = fs::read_to_string(root.join(file)).unwrap();
        for required in [
            "tools/language_gaps/LANGUAGE.txt",
            "python3 -I tools/check_language_functions.py --write",
            "take the version of the base",
            "`git rm`",
            "Never join both sides",
        ] {
            assert!(text.contains(required), "{file}: {required}");
        }
    }
}
