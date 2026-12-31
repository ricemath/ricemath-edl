#!/bin/sh
# Test of tools/lint.sh in a temporary git repository with two language folders (go, cobol)
# and a small PATH with false linters: no real tool is needed.
set -eu
root=$(cd "$(dirname "$0")/.." && pwd)
T=$(mktemp -d)
trap 'rm -rf "$T"' EXIT
mkdir -p "$T/bin" "$T/repo/tools" "$T/repo/go" "$T/repo/cobol" "$T/home"
cp "$root/tools/lint.sh" "$T/repo/tools/lint.sh"

# False linters: gofmt, go and golangci-lint pass; cobc fails on a file that holds the word BAD.
for tool in gofmt go golangci-lint; do printf '#!/bin/sh\nexit 0\n' >"$T/bin/$tool"; done
cat >"$T/bin/cobc" <<'E'
#!/bin/sh
for last; do :; done
! grep -q BAD "$last"
E
chmod +x "$T/bin/"*
for tool in sh git mktemp grep sort cut sed rm touch cat tee dirname test printf expr xargs; do
    path=$(command -v "$tool") || { echo "test: $tool is missing" >&2; exit 1; }
    ln -s "$path" "$T/bin/$tool" 2>/dev/null || true
done

cd "$T/repo"
export HOME="$T/home"
git init -q .
git config user.email t@example.invalid
git config user.name t
echo 'package a' >go/a.go
echo 'IDENTIFICATION DIVISION.' >cobol/a.cob
git add -A
git commit -q -m start
git update-ref refs/remotes/origin/main HEAD

run() { PATH="$T/bin" sh tools/lint.sh "$@" 2>&1; }

# Given a clean branch, the script names no language.
out=$(run) || { echo "FAIL: clean branch exits 1: $out" >&2; exit 1; }
case $out in *"lint: "*) echo "FAIL: clean branch names a language: $out" >&2; exit 1 ;; esac

# Given a new file that is not in git, only that language is linted.
echo 'package b' >go/b.go
out=$(run) || { echo "FAIL: new go file exits 1: $out" >&2; exit 1; }
case $out in *"lint: go is done"*) ;; *) echo "FAIL: go not linted: $out" >&2; exit 1 ;; esac
case $out in *cobol*) echo "FAIL: cobol linted: $out" >&2; exit 1 ;; esac
rm go/b.go

# Given a finding, the script exits 1 and names the language.
echo 'BAD' >cobol/a.cob
git add -A
if out=$(run); then echo "FAIL: a finding exits 0: $out" >&2; exit 1; fi
case $out in *"lint: cobol has findings"*) ;; *) echo "FAIL: language not named: $out" >&2; exit 1 ;; esac

# Given a tool that is not installed, the script fails.
echo 'IDENTIFICATION DIVISION.' >cobol/a.cob
rm "$T/bin/cobc"
if out=$(run cobol); then echo "FAIL: a missing tool exits 0: $out" >&2; exit 1; fi

echo "lint script test: ok"
