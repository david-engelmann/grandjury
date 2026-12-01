#!/usr/bin/env bash
# Rerun every recorded example reading and compare it byte for byte
# with the committed golden file.
#
# Run from the root of a clone after building the binary.
#   cargo build --release
#   bash examples/verify.sh
#
# Set GRANDJURY to point at another binary.
set -u -o pipefail
cd "$(dirname "$0")/.."
bin="${GRANDJURY:-./target/release/grandjury}"
if [ ! -x "$bin" ]; then
  echo "no binary at $bin, run cargo build --release first" >&2
  exit 2
fi

checked=0
failed=0

check() {
  golden="examples/$1"
  shift
  checked=$((checked + 1))
  if "$bin" "$@" | cmp -s - "$golden"; then
    echo "ok   $golden"
  else
    failed=$((failed + 1))
    echo "FAIL $golden (grandjury $*)"
  fi
}

# Single poll readings.
check stadium-golden.txt stadium examples/recorded_poll.json
check cost-golden.txt cost examples/recorded_poll.json examples/prices.json
check pilot-stadium-golden.txt stadium examples/pilot_poll.json
check pilot-cost-golden.txt cost examples/pilot_poll.json examples/prices.json
check full-stadium-golden.txt stadium examples/full_poll.json
check full-cost-golden.txt cost examples/full_poll.json examples/full-prices.json

# The agreement reading over the forty full polls, and the wave comparison.
check full-agreement-golden.txt agreement examples/full/poll-*.json
check wave-comparison-golden.txt compare examples/pilot examples/wave

# Every set reading runs over the three recorded sets in the same order.
sets=(pilot examples/pilot full examples/full wave examples/wave)
for command in census ledger dissent swing minority bench pool aggregate \
  canvass roll muster margin accord standing answers pairs shares; do
  check "$command-golden.txt" "$command" "${sets[@]}"
done

echo "$checked checked, $failed failed"
[ "$failed" -eq 0 ]
