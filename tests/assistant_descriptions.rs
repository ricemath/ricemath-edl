//! Assistant metadata must name recorded sources and the Python package forms.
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
fn catalogue_sources_resolve_and_forms_match_the_package() {
    python(&[
        "-c",
        r#"
import ast
import json
import tomllib
from pathlib import Path

root = Path.cwd()
data = json.loads((root / 'docs/assistant/functions.json').read_text())
module = ast.parse((root / 'python/pyrmathedl/functions.py').read_text())
functions = {node.name for node in module.body if isinstance(node, ast.FunctionDef)}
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
"#,
    ]);
}
