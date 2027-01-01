# Each Rust function is compared with an independent mpmath calculation on new random inputs.
step "random inputs: Rust functions against independent references"
need() {
    command -v "$1" >/dev/null 2>&1 || {
        printf 'random reference: required tool missing: %s\n' "$1" >&2
        exit 1
    }
}
need python3
python3 -I tools/random_check.py --reference --complete
