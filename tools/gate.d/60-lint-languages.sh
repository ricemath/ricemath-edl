# Lint of the languages other than Rust and Python (tools/lint.sh), and its test.
step "lint script: all languages, and the test of the script"
sh tools/lint.sh --all
sh tests/lint_script.sh
