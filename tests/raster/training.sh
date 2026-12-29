#!/bin/bash
# Enter local training on the private Xvfb display, then capture a rendered arena frame.
set -euo pipefail
wine "$1" -B "$2" training &
game=$!
trap 'kill "$game" 2>/dev/null || true' EXIT
for ((i = 0; i < 550; ++i)); do
    if [[ -f menu.ready ]]; then break; fi
    kill -0 "$game"
    sleep 0.1
done
[[ -f menu.ready ]] || exit 1
sleep 1.4
for point in "527 410" "544 741" "544 741"; do
    read -r x y <<< "$point"
    xdotool mousemove "$x" "$y"
    sleep 0.22
    xdotool mousedown 1
    sleep 0.14
    xdotool mouseup 1
    sleep 1.2
done
sleep 8
for key in Right space space Left space; do
    if ! kill -0 "$game" 2>/dev/null; then break; fi
    xdotool keydown "$key"
    sleep 0.22
    xdotool keyup "$key"
    sleep 0.4
done
wait "$game"
trap - EXIT
