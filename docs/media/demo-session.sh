#!/usr/bin/env bash
# Recorded terminal demo session for grandjury.
set -u

type_command() {
  printf '\033[1;33m$\033[0m '
  local text="$1" i
  for ((i = 0; i < ${#text}; i++)); do
    printf '%s' "${text:i:1}"
    sleep 0.03
  done
  sleep 0.4
  printf '\n'
}

run() {
  type_command "$1"
  eval "$1"
  sleep "${2:-2}"
}

cd "$(dirname "$0")/../.."
command -v grandjury >/dev/null || { echo "grandjury is not on PATH" >&2; exit 2; }

run 'grandjury tally examples/recorded_poll.json' 3
run 'grandjury cost examples/recorded_poll.json examples/prices.json' 2
run 'clear' 0
run 'grandjury agreement examples/pilot_poll.json examples/full_poll.json' 4
