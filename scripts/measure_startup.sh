#!/usr/bin/env bash
# Measure how long LunarTune takes to put a window on the screen.
#
# The app writes every startup step to ~/.lunartune/startup.log with a
# timestamp, and this script adds the one thing the app cannot know: the
# moment the window actually appeared on the display.
#
# Usage: scripts/measure_startup.sh <path-to-app-image> [runs]
#
# Set DISPLAY to an existing X server, or let the script start its own Xvfb.
# The app is killed once the window is up; this measures startup, not runtime.

set -uo pipefail

APP_IMAGE="${1:?usage: measure_startup.sh <app-image-dir> [runs]}"
RUNS="${2:-3}"
LOG="$HOME/.lunartune/startup.log"

if [ ! -x "$APP_IMAGE/bin/LunarTune" ]; then
  echo "no launcher at $APP_IMAGE/bin/LunarTune" >&2
  exit 2
fi

STARTED_XVFB=""
if [ -z "${DISPLAY:-}" ]; then
  if ! command -v Xvfb >/dev/null; then
    echo "no DISPLAY and no Xvfb; cannot measure" >&2
    exit 2
  fi
  Xvfb :99 -screen 0 1600x1000x24 >/dev/null 2>&1 &
  STARTED_XVFB=$!
  export DISPLAY=:99
  sleep 2
fi

cleanup() {
  [ -n "$STARTED_XVFB" ] && kill "$STARTED_XVFB" 2>/dev/null
  return 0
}
trap cleanup EXIT

now_ms() {
  date +%s%3N
}

for run in $(seq 1 "$RUNS"); do
  rm -f "$LOG"
  # Clear any window left over from a previous run.
  xdotool search --name "LunarTune" 2>/dev/null | xargs -r xdotool windowunmap 2>/dev/null

  start=$(now_ms)
  "$APP_IMAGE/bin/LunarTune" >/tmp/lunartune-measure.out 2>&1 &
  app_pid=$!

  appeared=""
  for _ in $(seq 1 1200); do
    if xdotool search --name "^LunarTune$" >/dev/null 2>&1; then
      appeared=$(now_ms)
      break
    fi
    if ! kill -0 "$app_pid" 2>/dev/null; then
      break
    fi
    sleep 0.1
  done

  if [ -n "$appeared" ]; then
    echo "run $run: window up after $((appeared - start)) ms"
  else
    echo "run $run: NO WINDOW (app exited after $(( $(now_ms) - start )) ms)"
    tail -5 /tmp/lunartune-measure.out 2>/dev/null | sed 's/^/    /'
  fi

  if [ -f "$LOG" ]; then
    # The app writes its own timeline: every step is prefixed with the
    # milliseconds since the app started, so the numbers can be read as they
    # are. "first frame drawn" is the moment the window became visible.
    sed -n 's/^\[+\([0-9]*\)ms\] /\1 ms  /p' "$LOG" | sed 's/^/    /'
  fi

  kill "$app_pid" 2>/dev/null
  wait "$app_pid" 2>/dev/null
  sleep 1
done
