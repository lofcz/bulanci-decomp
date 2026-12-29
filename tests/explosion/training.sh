#!/bin/bash
set -euo pipefail
wine "$1" -B "$2" &
game=$!
trap 'kill "$game" 2>/dev/null || true' EXIT
for ((i = 0; i < 600; i++)); do
    [[ -e menu ]] && break
    kill -0 "$game"
    sleep 0.1
done
test -e menu
sleep 1
for point in "527 410" "544 741" "544 741"; do
    read -r x y <<< "$point"
    xdotool mousemove "$x" "$y" sleep 0.22 mousedown 1 sleep 0.14 mouseup 1
    sleep 0.6
done
sleep 7
for key in space space space space space space space space Left space space Up space Down space Right space; do
    [[ -e done ]] && break
    xdotool keydown "$key" sleep 0.22 keyup "$key"
    sleep 0.4
done
wait "$game"
trap - EXIT
