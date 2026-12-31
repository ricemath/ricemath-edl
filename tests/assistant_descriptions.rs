//! Assistant catalogue checks use the Python package and the shipped checker.
use std::process::Command;

fn python(arguments: &[&str]) {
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

#[test]
fn missing_entry_bad_example_and_unmatched_question_are_detected() {
    python(&["tools/check_assistant.py", "pyrmathedl", "--self-test"]);
}

#[test]
fn public_functions_examples_and_questions_pass() {
    python(&["tools/check_assistant.py", "pyrmathedl"]);
}

#[test]
fn catalogue_sources_resolve_and_forms_match_the_package() {
    python(&[
        "-c",
        r#"
import json
import tomllib
from pathlib import Path
import pyrmathedl

root = Path.cwd()
data = json.loads((root / 'docs/assistant/functions.json').read_text())
works = {}
for part in sorted((root / 'docs/bibliography/works.d').glob('*.toml')):
    works.update(tomllib.loads(part.read_text()))
for entry in data['functions']:
    source = entry['source']
    assert source in {'derivation', 'definition'} or source in works, (entry['function'], source)
    expected = [entry['function'] + suffix for suffix in
                ('_u', '_propagate', '_f32', '_batch', '_exact')
                if hasattr(pyrmathedl, entry['function'] + suffix)]
    assert entry['forms'] == expected, (entry['function'], expected)
print('assistant metadata: sources and forms match')
"#,
    ]);
}
