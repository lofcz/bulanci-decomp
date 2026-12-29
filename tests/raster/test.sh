#!/bin/bash
# Run from any directory. Only --live needs the original, Wine and Frida.
set -euo pipefail
cd "$(dirname "$0")/../.."
root=$PWD
src=$root/tests/raster
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cd "$work"
"${CXX:-g++}" -std=c++03 -O2 -Wall -Wextra -Werror -pedantic "$src/reference.cpp" -o reference
python3 "$src/vectors.py" generate > input.bin
./reference < input.bin > portable.bin
python3 "$src/vectors.py" check < portable.bin
if [[ ${1:-} != --live ]]; then exit 0; fi

runtime=${BULANCI_FRIDA_HOME:-"$HOME/.local/share/bulanci-frida"}
tools="$root/tools/msvc8"
export WINEDEBUG=-all LIBGL_ALWAYS_SOFTWARE=1
wine "$tools/Bin/cl.exe" /nologo /O2 /W3 /WX /MT /LD /I"Z:$tools/Include" \
    "Z:$src/reference.cpp" /link /LIBPATH:"Z:$tools/Lib" /OUT:reference.dll
cp "$root/orig/bulanci.exe" bulanci.exe
export WINEPREFIX=${RASTER_WINEPREFIX:-"$runtime/wine"}
for mode in audit original replacement; do
    flock -o "$WINEPREFIX/../trace.lock" xvfb-run -a -s '-screen 0 1024x768x16' \
        wine "$runtime/python.exe" -B "Z:$src/probe.py" "$mode"
    if [[ $mode == audit ]]; then cmp portable.bin original.bin; fi
done
if cmp -s original.raw replacement.raw; then
    echo "Captured menu frames are identical"
else
    echo "Separate menu frames differ. Check the animation phase and the frame hashes." >&2
fi
if [[ -n ${RASTER_FRAME_DIR:-} ]]; then
    cp original.raw replacement.raw "$RASTER_FRAME_DIR/"
fi
