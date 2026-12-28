#!/usr/bin/env bash
set -u -o pipefail
cd "$(dirname "$0")/.."

if [ -n "${GRANDJURY:-}" ]; then
  bin="${GRANDJURY}"
  if [ ! -x "$bin" ]; then
    echo "explicit GRANDJURY binary is not executable at $bin" >&2
    exit 2
  fi
else
  target_dir="${CARGO_TARGET_DIR:-./target}"
  if [ -x "$target_dir/release/grandjury" ]; then
    bin="$target_dir/release/grandjury"
  elif [ -x "$target_dir/release/grandjury.exe" ]; then
    bin="$target_dir/release/grandjury.exe"
  elif command -v grandjury >/dev/null 2>&1; then
    bin="$(command -v grandjury)"
  else
    cargo build --release --locked --bin grandjury || exit 2
    if [ -x "$target_dir/release/grandjury" ]; then
      bin="$target_dir/release/grandjury"
    elif [ -x "$target_dir/release/grandjury.exe" ]; then
      bin="$target_dir/release/grandjury.exe"
    else
      echo "no binary built at $target_dir/release/grandjury" >&2
      exit 2
    fi
  fi
fi
checked=0
failed=0

check() {
  golden="examples/$1"
  shift
  checked=$((checked + 1))
  if "$bin" "$@" | cmp -s - "$golden"; then
    :
  else
    failed=$((failed + 1))
    echo "FAIL $golden (grandjury $*)"
  fi
}

check stadium-golden.txt stadium examples/recorded_poll.json
check cost-golden.txt cost examples/recorded_poll.json examples/prices.json
check pilot-stadium-golden.txt stadium examples/pilot_poll.json
check pilot-cost-golden.txt cost examples/pilot_poll.json examples/prices.json
check full-stadium-golden.txt stadium examples/full_poll.json
check full-cost-golden.txt cost examples/full_poll.json examples/full-prices.json
check full-agreement-golden.txt agreement examples/full/poll-*.json
check wave-comparison-golden.txt compare examples/pilot examples/wave
check forged-pages-score-golden.txt score examples/forged-pages examples/forged-pages/answer-key.json --prices examples/forged-pages/prices.json

sets=(pilot examples/pilot full examples/full wave examples/wave)
for command in census ledger dissent swing minority bench pool aggregate   canvass roll muster margin accord standing answers pairs shares; do
  check "${command}-golden.txt" "$command" "${sets[@]}"
done

echo "$checked checked, $failed failed"
[ "$checked" -gt 0 ] && [ "$failed" -eq 0 ]
