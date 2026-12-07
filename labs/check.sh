#!/bin/sh
set -eu
cd "$(dirname "$0")"
tmp=$(mktemp -d "${TMPDIR:-/tmp}/refactoring-scopes.XXXXXX")
trap 'rm -rf "$tmp"' EXIT
trap 'exit 1' HUP INT TERM
python3 scopes.py >"$tmp/python.txt"
rustc --edition=2021 -D warnings scopes.rs -o "$tmp/scopes"
"$tmp/scopes" >"$tmp/rust.txt"
diff -u "$tmp/python.txt" "$tmp/rust.txt"
cat "$tmp/python.txt"
