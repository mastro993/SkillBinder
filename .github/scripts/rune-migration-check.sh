#!/usr/bin/env bash
# Done-check for the Rune migration branch: passes only once SkillBinder runs on Rune with no
# GPUI left. Lives on `chore/migrate-to-rune` and is deleted at cut-over, when the crate graph
# policy in `xtask verify` holds the same rule.
#
#   .github/scripts/rune-migration-check.sh           # dependency and reference checks
#   .github/scripts/rune-migration-check.sh --smoke   # also the native smoke test on this OS
set -uo pipefail

cd "$(git rev-parse --show-toplevel)" || exit 2
failed=0

fail() {
  echo "FAIL $1"
  failed=1
}

# 1. The lockfile holds Rune from its repository and no GPUI package.
gpui_packages=$(grep -E '^name = "gpui' Cargo.lock | sed -E 's/name = "(.*)"/\1/' | sort -u)
if [ -n "$gpui_packages" ]; then
  fail "Cargo.lock still holds GPUI packages: $(echo "$gpui_packages" | tr '\n' ' ')"
else
  echo "ok   Cargo.lock holds no GPUI package"
fi
if grep -q 'source = "git+https://github.com/anomalyco/rune' Cargo.lock; then
  echo "ok   Cargo.lock holds Rune from github.com/anomalyco/rune"
else
  fail "Cargo.lock holds no Rune package from github.com/anomalyco/rune"
fi

# 2. Nothing outside history mentions GPUI: decision records and recorded evidence keep theirs.
references=$(git grep -n -I -i -E 'gpui' -- . \
  ':(exclude)docs/adr/**' \
  ':(exclude)docs/native-gate/recorded-evidence*' \
  ':(exclude).github/scripts/rune-migration-check.sh' \
  ':(exclude)Cargo.lock')
if [ -n "$references" ]; then
  count=$(echo "$references" | wc -l | tr -d ' ')
  files=$(echo "$references" | cut -d: -f1 | sort -u | wc -l | tr -d ' ')
  fail "$count GPUI references remain in $files files; by area:"
  echo "$references" | cut -d: -f1 | awk -F/ '{ print ($2 == "" ? $1 : $1 "/" $2) }' \
    | sort | uniq -c | sort -rn | sed 's/^/       /'
else
  echo "ok   no GPUI reference outside ADRs and recorded evidence"
fi

# 3. The native smoke test renders every product screen on this OS.
if [ "${1:-}" = "--smoke" ]; then
  data_dir=$(mktemp -d)
  if cargo run -p skillbinder --features native-test --locked -- \
      --smoke-test --data-dir "$data_dir" 2>&1 | grep -q NATIVE_SMOKE_OK; then
    echo "ok   native smoke test printed NATIVE_SMOKE_OK"
  else
    fail "native smoke test did not print NATIVE_SMOKE_OK"
  fi
  rm -rf "$data_dir"
fi

if [ "$failed" -ne 0 ]; then
  echo "Rune migration: not done"
  exit 1
fi
echo "Rune migration: done"
