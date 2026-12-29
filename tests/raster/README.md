# Raster behavior reference

This isolated C++03 oracle covers the callbacks at 43CE50–44573F selected
by the five dispatch tables starting at 4B08C8.
Its own types keep it independent of the engine ABI. The code earns no
machine-code matching credit and leaves the production tables unchanged.

Run `bash tests/raster/test.sh` with GCC or Clang and Python 3.9+.
The deterministic inputs cover all 112 callbacks in 19,264 records and
all 65,536 mask/opacity pairs on each of 21 mixed paths in 21,504 more.
The two SHA-256 values in `vectors.py` cover complete records returned
by the original, including signed pitches, padding and overlapping copies.

Run `bash tests/raster/test.sh --live` to repeat the comparison against a
disposable copy of `orig/bulanci.exe`. This uses the repo VC8 tools, Wine,
Xvfb and the Windows x86 Python/Frida setup from `scripts/frida/trace_leaf.sh`.
Use `RASTER_WINEPREFIX` for a separate configured windowed Wine prefix.
Set `RASTER_FRAME_DIR` to an existing absolute scratch directory to keep the
two raw RGB565 frames. All other generated files stay in a temporary directory.

The live test waits for the game's blend table, calls each original through
its dispatch slot and compares all output bytes with the portable run. It also
captures the first menu frame after button rendering in two fresh processes.
In the second, Frida temporarily swaps the table entries after menu construction.
Each call runs the original, restores its input, runs the DLL, and compares
the entire affected span before leaving the DLL output in place. A mismatch
or failed DirectDraw presentation fails the test. Independent launches can
capture different phases of the animated Start button, so whole-frame hashes
are reported separately.

In the integrated run all 40,768 records agreed. The menu exercised 142 calls
across ten slots. Both 800 × 600 frames were identical, with SHA-256
`aca50be6bdef12142d26333c5bb80baebbe3f4202aceb1a04c731bb93f6ce0c9`.

## Calling the oracle

Use `Raster::Lookup(mode, source * 8 + destination)` with a `Raster::Job`.
Supply equal preclipped rectangle sizes and valid row-zero pointers for
each signed stride. Unsupported combinations return a null kernel.

- Packed indices start at the most significant bits. Keys compare the raw
  source pixel. Direct-to-indexed conversion uses the first exact palette
  match and falls back to zero.
- Opaque 4-bit to BGR24 expansion writes a fourth byte after each triplet.
  The caller must provide one extra writable byte after every run.
- Overlapping same-format copies move forward in four-byte units, then bytes.
- Mixed coverage is `max(0, mask + (opacity & 255) - 255)`. RGB deltas truncate
  toward zero. The fourth destination byte comes from the source even at zero
  coverage unless the key skips the pixel.
