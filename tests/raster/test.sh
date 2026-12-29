#!/bin/bash
# Run from any directory. Only --live needs the original, Wine and Frida.
set -euo pipefail
cd "$(dirname "$0")/../.."
root=$PWD
src=$root/tests/raster
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cd "$work"
"${CXX:-g++}" -std=c++03 -O2 -Wall -Wextra -Werror -pedantic \
    -I"$src/portable" -I"$root/include/bulanci" "$src/reference.cpp" \
    "$root/src/bulanci/CDSRasterBlit.cpp" -o reference
python3 "$src/vectors.py" generate > input.bin
./reference < input.bin > portable.bin
python3 "$src/vectors.py" check < portable.bin
if [[ ${1:-} != --live ]]; then exit 0; fi

runtime=${BULANCI_FRIDA_HOME:-"$HOME/.local/share/bulanci-frida"}
export WINEDEBUG=-all LIBGL_ALWAYS_SOFTWARE=1
native=()
modes=(audit original replacement)
if [[ -n ${RASTER_NATIVE_DIR:-} ]]; then
    native=(--linked "$RASTER_NATIVE_DIR")
    mkdir linked
    cp "$RASTER_NATIVE_DIR/bulanci.exe" linked/
    modes+=(linked)
fi
python3 -B "$src/tables.py" --dll "$work" "${native[@]}"
mkdir game home tmp
export HOME="$work/home" TMPDIR="$work/tmp"
cp "$root/orig/bulanci.exe" game/
export WINEPREFIX=${RASTER_WINEPREFIX:-"$runtime/wine"}
for mode in "${modes[@]}"; do
    flock -o "$WINEPREFIX/../trace.lock" xvfb-run -a -s '-screen 0 1024x768x16' \
        wine "$runtime/python.exe" -B "Z:$src/probe.py" "$mode"
    if [[ $mode == audit ]]; then cmp portable.bin original.bin; fi
    if [[ $mode == linked ]]; then cmp original.bin linked.bin; fi
done
flock -o "$WINEPREFIX/../trace.lock" xvfb-run -a -s '-screen 0 1280x1024x16' \
    bash "$src/training.sh" "$runtime/python.exe" "Z:$src/probe.py"
if cmp -s original.raw replacement.raw; then
    echo "Captured menu frames are identical"
else
    echo "Separate menu frames differ. Check the crosshair, animation phase and frame hashes." >&2
fi
if [[ -n ${RASTER_FRAME_DIR:-} ]]; then
    cp original.raw replacement.raw training.raw "$RASTER_FRAME_DIR/"
fi
