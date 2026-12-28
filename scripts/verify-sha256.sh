#!/usr/bin/env sh
# verify-sha256.sh FILE EXPECTED_SHA256
set -eu
file="${1:?file}"
expected="${2:?expected sha256 hex}"
expected="$(printf '%s' "$expected" | tr '[:upper:]' '[:lower:]')"
actual="$(sha256sum "$file" | awk '{print tolower($1)}')"
if [ "$actual" != "$expected" ]; then
    echo "error: checksum mismatch for $file" >&2
    echo "  expected: $expected" >&2
    echo "  actual:   $actual" >&2
    exit 1
fi
