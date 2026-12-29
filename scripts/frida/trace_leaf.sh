#!/bin/sh
# Headless Wine launcher. In ~/.local/share/bulanci-frida unpack the
# Windows x86 Python 3.11.9 embedded zip and Frida 17.18.0 win32 wheel.
# In that runtime's Wine prefix set the 32-bit DWORD Windowed to 1 under
# HKLM\Software\SleepTeam\Bulanci for DirectDraw in Xvfb.
# Usage: sh scripts/frida/trace_leaf.sh 0x401060 --stack 4
set -eu
runtime=${BULANCI_FRIDA_HOME:-"$HOME/.local/share/bulanci-frida"}
export WINEPREFIX="$runtime/wine" WINEDEBUG=-all LIBGL_ALWAYS_SOFTWARE=1
cd "$(dirname "$0")/../.."
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cp orig/bulanci.exe "$work/"
# Serialize agents sharing the same Wine prefix and registry.
flock -o "$runtime/trace.lock" xvfb-run -a -s '-screen 0 1024x768x16' wine "$runtime/python.exe" \
    scripts/frida/trace_leaf.py --exe "Z:$work/bulanci.exe" "$@"
