#!/usr/bin/env bash
# Recorded terminal demo session for grandjury.
set -u

type_command() {
  printf '\033[1;33m$\033[0m '
  local text="$1" i
  for ((i = 0; i < ${#text}; i++)); do
    printf '%s' "${text:i:1}"
    sleep 0.025
  done
  sleep 0.35
  printf '\n'
}

run() {
  type_command "$1"
  eval "$1"
  sleep "${2:-2}"
}

cd "$(dirname "$0")/../.."
command -v grandjury >/dev/null || { echo "grandjury is not on PATH" >&2; exit 2; }

run 'grandjury score examples/forged-pages examples/forged-pages/answer-key.json --prices examples/forged-pages/prices.json' 4
run 'clear' 0
run 'grandjury gate examples/forged-pages/poll-09.json --min-valid 6 --min-share 3/4 --require-accord' 3
run 'grandjury tally examples/recorded_poll.json --json' 3
