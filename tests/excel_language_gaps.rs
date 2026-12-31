//! Given/When/Then coverage of the Office.js language-gap task.
use std::path::Path;
use std::process::Command;

#[test]
fn excel_requested_c_calls_have_wrappers_or_documented_reasons() {
    // Given the Office.js package, when checking C-header coverage, then every
    // requested name is implemented or has an explicit coverage-table row.
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let checked = Command::new("python3")
        .args(["-I", "tools/check_language_functions.py"])
        .current_dir(root)
        .output()
        .unwrap();
    assert!(checked.status.success(), "{}", String::from_utf8_lossy(&checked.stderr));
    let gaps = root.join("tools/language_gaps/excel.txt");
    assert!(!gaps.exists(), "the 34 Office.js gaps must all be resolved");
}

#[test]
fn excel_replays_generated_data_and_settings_cases() {
    // Given generated oracle data, when invoking Office.js aliases and settings
    // functions, then ranges, values, errors and settings round trips agree.
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let replay = Command::new("node")
        .args([
            "excel/tests/replay.test.ts",
            "target/wasm32-unknown-unknown/release/ricemath_edl_wasm.wasm",
        ])
        .current_dir(root)
        .output()
        .unwrap();
    assert!(replay.status.success(), "{}\n{}",
        String::from_utf8_lossy(&replay.stdout), String::from_utf8_lossy(&replay.stderr));
}
