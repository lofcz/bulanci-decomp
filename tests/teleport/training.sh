#!/bin/bash
# All input is confined to this test's Xvfb display.
set -euo pipefail
wine "$1" -B "$2" &
game=$!
trap 'kill "$game" 2>/dev/null || true' EXIT
wait_for_training_event() {
    for ((i = 0; i < 600; ++i)); do
        if [[ -f $1 ]]; then return; fi
        kill -0 "$game"
        sleep 0.1
    done
    echo "Missing training event $1" >&2
    exit 1
}
wait_for_training_event menu.ready
sleep 1.4
for point in "527 410" "544 741" "544 741"; do
    read -r x y <<< "$point"
    xdotool mousemove "$x" "$y" sleep 0.22 mousedown 1 sleep 0.16 mouseup 1
    sleep 1.2
done
wait_for_training_event arena.ready
sleep 0.75
for ((i = 0; i < 10; ++i)); do
    if [[ -f started ]]; then break; fi
    xdotool keydown space sleep 0.22 keyup space
    sleep 0.5
done
wait "$game"
trap - EXIT
