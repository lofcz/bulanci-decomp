# Raster callback tests

The production C++03 callbacks in `src/bulanci/CDSRasterBlit.cpp` cover
43CE50–44573F. Their pixel behavior is tested against the original. The
five dispatch tables match the original data after relocation. The compiled
callback bodies differ from the original and earn no byte-match credit.

## Portable regression

Run `bash tests/raster/test.sh` with GCC or Clang and Python 3.9+.
The host build uses the engine sources and a small Win32 type shim.
The deterministic inputs cover all 112 callbacks in 19,264 records and
all 65,536 mask/opacity pairs on each of 21 mixed paths in 21,504 more.
Another 2,048 records move overlapping rows in eight directions with both
pitch signs through all 16 same-format callbacks. The SHA-256 values in
`vectors.py` cover complete records returned by the original, including padding.

## Original dispatch data

Run `python3 -B tests/raster/tables.py` with the original executable and
repository VC8 toolchain. Add `--tsv /tmp/raster.tsv` to list all 320 slots.
The checker reads the table bases from the five `BlitDispatch` loads,
checks the independent function ranges against the executable, and uses
the template arguments in each COFF symbol to bind the target in original
function order. Applying 112 i386 DIR32 relocations must reproduce all
1,280 bytes at 4B08C8, including 208 empty slots.

## Live comparison

Run `bash tests/raster/test.sh --live` with Wine, Xvfb, xdotool and the
Windows x86 Python/Frida setup from `scripts/frida/trace_leaf.sh`.
Use `RASTER_WINEPREFIX` for a separate configured windowed Wine prefix.
Set `RASTER_FRAME_DIR` to an existing absolute scratch directory to keep
the three raw 800 × 600 RGB565 captures.

The shared image probe builds a temporary VC8 DLL from the complete
`CDSImage`, `CDSRasterBlit`, `CDSRect` and allocator units. The table check
uses the object from that build. A disposable game copy runs every input
through the original and rebuilt slots. Both results must agree with the
portable build over the entire record.

To test the linked game as well, run
`RASTER_NATIVE_DIR="$PWD/build/native" bash tests/raster/test.sh --live`.
The directory must contain a matching `bulanci.exe` and `bulanci.map`.
The probe checks each slot against the linked symbol, launches a private
copy and compares its callback outputs with the retail records. It also
compares the linked image dispatcher with the DLL on the same image cases.

A further 212 comparisons use engine-owned images and the full
`IDSImage::BlitDispatch` path. The probe checks clipped copies and forced
fallbacks for all 49 format pairs, then keyed, opacity, mask and combined
blits for each of the 21 direct-color pairs. Thirty cases cover picture and
font palettes, a masked poem strip, cursor row and column saves and restores,
bitmap conversion, inherited opacity for disabled controls, actor opacity
overrides with and without a mask, overlapping scrolls, and empty or mismatched
bounds. Zero and inverted heights are tested at dispatch because the raster
loops require positive dimensions. These cases require
the expected change or no-op in retail. The test compares all allocated
destination bytes, including palettes, padding and untouched pixels.

Separate launches capture the original menu, the menu with native image
dispatch and a local training frame. During rendering, each original
dispatcher call runs first. The probe restores the destination, calls the
DLL with the same borrowed images and options, compares the complete
destination plane and leaves the DLL result on screen. Menu and training
must retain changed RGB565 pixels from a button and the main actor sprite
respectively through the end of the same frame.
The test captures the composed backbuffer before unlock and requires
successful DirectDraw presentation. Independent menu launches can capture
different crosshair positions or phases of the animated Start button, so
whole-frame hashes are reported separately.

## Pixel conventions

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
