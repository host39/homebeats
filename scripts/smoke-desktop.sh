#!/usr/bin/env bash
# Starts a built desktop app and waits until its page has reached the device's API: the web view
# works, and the bundle, the content security policy, and the loopback address fit together.
set -euo pipefail

: "${1:?Usage: scripts/smoke-desktop.sh <program> [argument...]}"
SECONDS_TO_WAIT=60

log="$(mktemp)"
# `xvfb-run` sends the errors of its program to standard output.
"$@" > "$log" 2>&1 &
pid=$!
trap 'kill "$pid" 2>/dev/null || true; rm -f "$log"' EXIT

for ((second = 0; second < SECONDS_TO_WAIT; second++)); do
  if grep -q 'device.page.connected' "$log"; then
    echo "The page connected after ${second} s."
    exit 0
  fi
  kill -0 "$pid" 2>/dev/null || break
  sleep 1
done

echo "The page did not connect:" >&2
cat "$log" >&2
exit 1
