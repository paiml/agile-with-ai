#!/usr/bin/env bash
# lab-proof.sh -> exit 0 the lab proves itself, 1 it does not.
# The suite must run on both sides, fail every test on starter/ and pass every test on solution/.
set -euo pipefail
root=$(cd "$(dirname "$0")/.." && pwd)
lab="$root/labs/agile-with-ai/lab-5-split-and-five-whys"
target="$root/target/lab-proof"
side() { # side NAME EXPECTED_SUMMARY EXPECTED_EXIT
  local out rc=0
  out=$(cargo test --quiet --offline --no-fail-fast --test '*' --manifest-path "$lab/$1/Cargo.toml" --target-dir "$target/$1" 2>&1) || rc=$?
  printf '%s\n' "$out" | grep -E '^test result:' || { printf '%s\n' "$out"; echo "RED $1: the suite did not run"; exit 1; }
  printf '%s\n' "$out" | grep -qF "$2" || { echo "RED $1: expected '$2'"; exit 1; }
  [ "$rc" -eq "$3" ] || { echo "RED $1: exit $rc, expected $3"; exit 1; }
  echo "$1: exit $rc as expected"
}
side starter '0 passed; 3 failed' 101
side solution '3 passed; 0 failed' 0
echo "lab proof OK"
