# bulanci_unpack

Phase 1 of the assets-first remaster: decodes the custom container used by
`bulanci.exe` (PE overlay), `.eap` (compiled level bundle) and `.eapres`
(editor-level XML), and writes every embedded resource to disk.

The format was reverse-engineered from the decompiled `Editor.exe`:

- Container: [`editor_il_spy/Editor/GZipStream.cs`](../../editor_il_spy/Editor/GZipStream.cs)
- `.eap` resource layout: [`editor_il_spy/Editor/Level.cs`](../../editor_il_spy/Editor/Level.cs) (`Compile()`) and [`editor_il_spy/Editor/ResourceItem.cs`](../../editor_il_spy/Editor/ResourceItem.cs) (`WriteHeader()`)
- Resource-specific encoders: files under [`editor_il_spy/Editor.ResourceItems/`](../../editor_il_spy/Editor.ResourceItems)
- Script bytecode header: [`editor_il_spy/Editor.Scripts/Script.cs`](../../editor_il_spy/Editor.Scripts/Script.cs), opcodes in [`editor_il_spy/Editor.Scripts/Opcode.cs`](../../editor_il_spy/Editor.Scripts/Opcode.cs)

## Requirements

Python 3.10+ (uses only `zlib`, `struct`, `argparse`, `json`, `pathlib`,
`dataclasses`, `xml.etree` — all standard library).

## Usage

```text
python tools/bulanci_unpack/bulanci_unpack.py overlay orig/bulanci.exe   -o unpacked/overlay
python tools/bulanci_unpack/bulanci_unpack.py eap     tutorial.eap       -o unpacked/tutorial_eap
python tools/bulanci_unpack/bulanci_unpack.py eapres  tutorial.eapres    -o unpacked/tutorial_eapres
python tools/bulanci_unpack/bulanci_unpack.py auto    <file>             -o unpacked/<name>

# Full batch: unpack bulanci.exe + every *.eap / *.eapres under orig/
python tools/bulanci_unpack/bulanci_unpack.py all
# Equivalent:
python tools/bulanci_unpack/bulanci_unpack.py all -i orig -o unpacked
# Keep existing files in target subdirs (default is to wipe each one first):
python tools/bulanci_unpack/bulanci_unpack.py all --no-clean
```

The `auto` subcommand routes a single file by extension (`.exe` -> overlay,
`.eap` -> eap, `.eapres` -> eapres).

The `all` subcommand is the repeatable batch driver: it walks `--input-dir`
(default `orig/`), routes each file the same way as `auto`, lands them under
`--output-dir/<subdir>/` (`bulanci.exe -> overlay/`, `<name>.eap ->
<name>_eap/`, `<name>.eapres -> <name>_eapres/`), and prints an aggregate
roll-up at the end (per-pack resource counts + a column flagging packs
that carry class-22 `BitmapBMP` resources). `.eap` files are auto-paired
with their sibling `.eapres` so manifest entries get the editor's
human-readable names. Non-container files in the input directory
(`Editor.exe`, `NAudio.dll`, `zlib.net.dll`, `hashes`, `.gitkeep`) are
silently skipped.

## Verify a directory of compiled maps

Run these commands from the repository root. The first reads each block,
checks the resource directory and decodes each level's title, version and GUID.
The second also uses the local Frida setup and the standalone build to compare
the game’s level table, lobby rows and displayed pixels against the reference.

```sh
python scripts/frida/map_catalog.py path/to/maps --static
python scripts/frida/map_catalog.py path/to/maps
```

The verifier writes `packs.json` and `verification.json` under
`build/verify/map-catalog` by default. A damaged block produces a nonzero exit
status even when the game can read the level description. The report lists
the affected resource IDs. If several rows share a GUID, the lobby resolves
each one to the last matching entry in its version-sorted table.

To test the images in each editor map, run
`python scripts/frida/map_previews.py path/to/maps`. The probe starts offline
training with the original files and separates duplicate GUIDs into different
sessions. It checks the selected file, the script key and every requested
image, then compares the displayed loading screen and first arena frame in
both builds. The probe records the script's music ID and passes zero to the
game's music setter to skip loading the track. The captures and per-file
hashes are under `build/verify/map-previews`. Use the catalog check above
to test the integrity of all resources, including audio.

## Output layout

```
<out-dir>/
  _raw.bin                                                  # full inflated payload (always)
  _manifest.json                                            # structured summary
  _payload.xml                                              # for .eapres
  res_<id>_<classId>_<ClassName>.bin                        # raw bytes of each resource (.eap only)
  res_<id>_<classId>_<ClassName>.jpg|.bmp|.mp3|.sign.json|.script.bin
                                                            # friendly companion for known ClassIDs
```

## Container format

```
+0    uint32  magic = 'GZIP' (0x50495A47)
+4    int64   dirOff  (offset relative to container start)
+12   ...     N consecutive blocks of up to 32 KiB each

@dirOff
      int64   uncompressedSize    (total inflated payload bytes)
      int32   indexLen
      byte[]  zlib-compressed array of (N+1) int64 chunk offsets.
              chunk_offsets[0]   == 12      (= first chunk position)
              chunk_offsets[N]   == dirOff  (= one past the last chunk)
              chunk_size[n]      = chunk_offsets[n+1] - chunk_offsets[n]
              decoded_size[n]    = min(32768, uncompressedSize - 32768*n)
```

The reader copies a block directly when its stored and decoded lengths
match. Otherwise it decompresses the block with zlib. The final block
can be short and uncompressed, as in Bulánci 1.00 and Combat Pillows 1.4.
The game's writer uses compression below an 80% size ratio. The editor
uses it whenever the compressed block is smaller.

For the `bulanci.exe` container, the start offset is the end of the last PE
section's raw data (the standard PE overlay convention).

## `.eap` bundle layout

```
int32 count
int32 format_tag                           // 8 for editor-compiled .eap (Level.Compile);
                                           // 32 for the native game's master pack inside
                                           // bulanci.exe's overlay. Treated as opaque.
repeat count times:
    int32 = 90                             // per-record marker (always 90)
    uint32 ID
    uint32 ClassID                         // see table below
    int64  Position                        // offset into the data section
    uint32 Size                            // payload size after the ClassID dword

data section:                              // back-to-back resource entries
    uint32 ClassID                         // duplicates the header ClassID
    byte[Size] payload                     // encoded per ClassID (see Editor.exe)
```

## Known `ClassID`s

The first half of the table is the editor-visible class set (defined in
[`editor_il_spy/Editor.ResourceItems/`](../../editor_il_spy/Editor.ResourceItems));
the second half is recovered from `bulanci.exe`'s master pack (format tag 32)
and was reverse-engineered from the binary plus its decompiled CDS\* classes.

| ClassID | Class             | Encoding                                                                                                   |
|---------|-------------------|------------------------------------------------------------------------------------------------------------|
| 21      | `BitmapJPEG`      | Raw JPEG bytes                                                                                             |
| 22      | `BitmapBMP`       | Raw BMP bytes                                                                                              |
| 28      | `BitmapSpecial`   | u32 w, u32 h, u32 marker, u32 stride, u32 field4, byte padA=0xFF, u32 paletteCount, byte hasUnpacked; then `paletteCount*4` palette entries (BGR + reserved) and `stride*height` packed pixels. When `hasUnpacked==1` an additional `width*height` "unpacked" buffer follows (the runtime cache; we ignore it). `marker` is a bpp tier (0=1bpp, 1=2bpp, 2=4bpp, 3=8bpp, 4=16bpp, 5=24bpp BGR, 6=32bpp); all of 0..5 decode to PNG today. `field4` is a transparent palette index for indexed variants or a transparent RGB sentinel for marker 5. |
| 43      | `AudioBank`       | `CDSWavStream` stores u32 dataLen, u16 channels, u16 bits, u32 freq, then `dataLen` bytes of little-endian PCM. The unpacker writes a companion `.wav`. |
| 48      | `Mp3`             | int32 dataLen, uint32 size, u16 channels, u16 bits, u32 freq, MP3 stream                                   |
| 52      | `BitmapSprite`    | Fixed 0x2c-byte header (11×u32: totalSize, encodedSize, encodedSize2, width, height, frameCount, channels=3, inMemSize, `flags` = frameCount-1, encodedSize3 = frame-0 size, packed `numInner`) followed by a back-to-back **animation-frame stream** (each frame: `u32 frameSize, u8 numInner`, then `numInner` inner chunks each prefixed by `u32 chunkSize, u8 opcode`). The first frame's 5-byte header overlaps file offsets 0x24..0x28. Header, frame stream **and** the per-opcode pixel decoders (RLE 0x00/0x0e, delta 0x04/0x0f, palette 0x09 = FLI/FLC `COLOR_256` with a cursor-based relative-skip, region 0x0a/0x0b/0x0c, transparent-index 0x0d, mask plane 0x0e/0x0f) are fully recovered on 130/130 master-pack samples; the unpacker emits a horizontal atlas sprite-sheet (RGBA PNG, one stripe per frame), an `*.atlas.json` sidecar describing frame size, frame count, ring-frame index, a top-level `timing` block (raw u16 ticks from opcode 0x0C with carry-forward semantics matching the runtime's `frameDelayOverrideMs`, see [`../../ghidra_analysis/anim_runtime.md`](../../ghidra_analysis/anim_runtime.md)), and per-frame metadata (engine opcodes applied, NotifyMove origin, `durationTicks` + `effectiveDurationTicks`, parsed `events: [{kind, x, y}]` records from opcode 0x0B = per-frame anchor/attachment points, transparent-index hits), and an `*.atlas.gif` animated preview (per-frame local color tables for palette-cycle sprites, transparent slot marked via GCE, infinite loop via Netscape extension). Sprites with no inline palette (~41 recolour variants) get a grayscale fallback palette. **Transparency follows the engine's actual three-tier model** (see `CDSFlxFile::DecodeFrame @ 0x00432c60`): (1) per-pixel mask plane at `consumer+0x20` populated by opcodes 0x0e/0x0f — used by 39/130 sprites and gated by the masked-blit dispatch table at `DAT_004b0bc8`; (2) explicit color-key index from opcode 0x0d → `CBulPicture+0x46d` for 3/130 sprites; (3) implicit opaque for the remaining ~88 sprites whose engine-level BG is masked by a higher-layer compositor — for those the unpacker tallies the RGB at every bitmap-perimeter pixel across every frame and treats the dominant RGB (when it covers >50% of perimeter pixels) as a synthetic chroma key, exactly matching the engine's chroma-key blit kernels at `DAT_004b0ac8`. See [`../../ghidra_analysis/sprite_container.md`](../../ghidra_analysis/sprite_container.md) and [`../../ghidra_analysis/flx_file_format.md`](../../ghidra_analysis/flx_file_format.md). |
| 54      | `MouseCursor`     | u32 totalSize, u32 frameCount, u32 …; small (8 KB) cursor frames + 24bpp BGR palette                       |
| 58      | `DsmInner`        | u32 nameLen, char[nameLen] filename, u64 FILETIME, u32 fileLen, byte[fileLen] payload. The master pack carries one `BULANCI.TMP` entry — an MZ-prefixed PE blob unrelated to `CDSDsmFile` (see `../../ghidra_analysis/dsm_file_format.md`). |
| 67      | `AudioBankIndex`  | `CDSAudioBank` stores u32 bankResourceID, u32 skipBytes, u32 sampleCount and u32[sampleCount] byte lengths. The first sample starts at `skipBytes`. Offsets and lengths use the index's 22,050 Hz units. In all five shipped banks the PCM source runs at 22,050 Hz, `skipBytes` is zero and `totalBankBytes` equals the source's `dataLen`. |
| 76      | `BitmapJpegAnim`  | `CDSDsmFile` synchronized MJPEG + 16-bit PCM movie: 36-byte `CDsmHeader` (`dwPayloadEndOffset`, `dwCanvasWidth/Height/PixelFormat`, `dwDurationMs`, `dwFrameCount`, `dwAudioByteCount`, `dwAudioFormatPacked`, `dwAudioSampleRate`) followed by `2 * dwFrameCount` interleaved `{u32 len, byte[len]}` chunks — one full JPEG (`FF D8 FF DB ...`) then one PCM-audio block per frame. We auto-extract every JPEG to `*.frameNNN.jpg` and concatenate every audio chunk into a single playable `*.audio.wav`. Full RE in `../../ghidra_analysis/dsm_file_format.md`. |
| 94      | `Sign`            | A packed date, two counted strings (content and copyright) and an edition byte. The editor uses UTF-16LE. The older Bulánci 1.00 and Combat Pillows packs use single-byte strings. The edition byte is optional before 2002-03-13. |
| 2026    | `Script`          | `CLevelScript`. int32 codeLen, int32 nExports, int32 nVars, byte[codeLen] bytecode, int32[nExports] entries — see disassembler below. |
| 2043    | `Poem`            | `CPoem`. u32 charCount, char[charCount] UTF-16LE consumed by the main-menu `CPoemScroller`. Inline markup is per-line (parsed by `TextShaper_LayOutAndRender @ 0x004375e0`, see [`../../ghidra_analysis/main_menu.md`](../../ghidra_analysis/main_menu.md) §9.3): `\n` = line break (no auto-wrap), `\1<text>\n` = CENTER, `\2<text>\n` = RIGHT, `\t` = 4-space tab, no prefix = LEFT. Typical layout is `\1Title\n` + verses + `\2by Author\n`. The unpacker writes the byte-faithful source to `*.bin` and a readable rendering to `*.txt` (each line prefixed with `[CENTER]` / `[RIGHT]` when the source carries the marker; tabs expanded; trailing `\0` stripped). |
| 2050    | `HistoryScript`   | [`CHistoryScript`](../../src/bulanci/CHistoryScript.cpp) uses the same header as class 2026. Its eight page opcodes include `CreateMovieView` at 52. |
| 2076    | `HelpScript`      | [`CHelpScript`](../../src/bulanci/CHelpScript.cpp) uses the same page operations through opcode 51. Opcode 52 creates a button. |

The per-language UI string pool used by every dialog in `bulanci.exe`
(`CDSStaticTexts`, 127 UTF-16LE entries) is **not** a `.eap` resource —
it's baked into the executable's `.data` section. Dump it with
[`../../ghidra_analysis/static_texts.py`](../../ghidra_analysis/static_texts.py); see
[`../../ghidra_analysis/static_texts.md`](../../ghidra_analysis/static_texts.md) for
the layout.

## Script bytecode disassembler

The unpacker writes `*.script.asm` for level, help and history scripts.
A function begins with a byte giving the number of local variables.
Commands can take nested expressions as arguments. This excerpt comes
from level resource 65858 in the 1.80 master pack.

```
fn export#1 @ 0x0093  ; Initialize()  -- sets up the level after CGaming binds the script
  ; varCount=0
    @0x0094  RegisterTimer(IntConst(0), Add(Mul(Rand(IntConst(0), IntConst(10)), IntConst(1000)), IntConst(5000)), IntConst(6))
    @0x00b6  LoadPreface(65640)
    @0x00bb  SetMusic(65869, 0)
    @0x00c4  SetInsertMode(IntConst(0))
    @0x00ca  InsertView(CreateImage(IntConst(0), IntConst(0), 65639))
```

All three script classes use [`CDSScript`](../../src/bulanci/CDSScript.cpp)
opcodes 0–44. [`CLevelScript`](../../src/bulanci/CLevelScript.cpp) adds
45–102. The [editor opcode list](../../editor_il_spy/Editor.Scripts/Opcode.cs)
covers a subset of these instructions. Help and history scripts use
their own opcodes 45–52.

### Level exports

The export index selects the event in
[`LevelEvent`](../../include/bulanci/GameEvent.h). The disassembler
keeps the original table order and uses sorted addresses to find
function boundaries. In resource 65859, export 10 (`Start`, `0x049a`)
precedes export 3 (`ImageNotify`, `0x04bc`) in the bytecode.

| Index | Signature | Meaning |
|---:|---|---|
| 0 | `Describe(language)` | Sets globals 0, 1 and 2 to the level title, version and GUID. |
| 1 | `Initialize()` | Builds the level after the arena binds the script. |
| 2 | `Shutdown()` | Runs before the arena releases its entities. |
| 3 | `ImageNotify(slot, marker)` | Reports a frame marker from a registered bitmap. |
| 4 | `Hit(victim, attacker, direction)` | Returns hit credit. The direction comes from the low two bits of the hit flags. |
| 5 | `HitSuccess(attacker, victim)` | Reports a credited hit to the attacker. |
| 6 | `Timer(index)` | Receives the index of the script timer that fired. |
| 7 | `EnterZone(zoneId, actorSlot)` | An actor entered a script trace area. |
| 8 | `LeaveZone(zoneId, actorSlot)` | An actor left a script trace area. |
| 9 | `Receive(stream)` | Receives a custom network payload with the communication stream rewound. |
| 10 | `Start()` | Runs when the arena is shown, before level music starts. |

[`CBulanciConfigStore`](../../src/bulanci/CBulanciConfigStore.cpp) reads the
level metadata. [`CGaming`](../../src/bulanci/CGaming.cpp) dispatches the
arena events and [`CLevelScript::OnTimer`](../../src/bulanci/CLevelScript.cpp)
dispatches timer events. The disassembler also follows `Call` targets
outside the export table, including the editor's
[`MakeTeleport`](../../editor_il_spy/Editor.Scripts/MakeTeleport.cs) helper.

### Page exports

Help and history use [`PageNavigation::BuildPage`](../../include/bulanci/PageNavigation.h)
at index 0. [`CHelpDlg`](../../src/bulanci/CHelpDlg.cpp) and
[`CHistoryDlg`](../../src/bulanci/CHistoryDlg.cpp) set the page view, then
call `BuildPage(argument)` with the integer 1 to populate it.

## Name resolution from `.eapres`

`tools/bulanci_unpack/bulanci_unpack.py eap LEVEL.eap -o out/` automatically
pairs `LEVEL.eap` with a sibling `LEVEL.eapres` (the editor's XML side car).
The names typed in the editor flow into each manifest entry's `name` field.
Override the side-car path with `--names-from PATH.eapres`.

## `BitmapSprite` (ClassID 52) palette resolution

The container, frame stream and per-opcode pixel decoders are fully
recovered and the unpacker emits indexed PNGs plus a per-sprite atlas.
**All 130/130 master-pack sprites now render in their authentic
colours.** 89 carry their palette inline via FLX opcode 0x09; the
remaining 41 are recolour variants that inherit the palette from the
most-recently-loaded inline-palette sibling — empirically confirmed
by the master pack's three load-order chains (`65715` → 32 followers,
`65753` → 1 follower, `65830` → 8 followers) and by visual
verification of the resulting renders. The unpacker mirrors that
runtime lookup by threading a 1024-byte ambient-palette state through
the per-pack `save_resource` loop, and each inheriting sprite's atlas
sidecar records the provenance under `paletteSource: "inherited"` and
`inheritedFrom: <sibling ID>`. The grayscale-ramp fallback is now
reserved for the (currently empty) corner case where a sprite has
neither an inline palette nor any sibling to inherit from. See
[`../../ghidra_analysis/sprite_container.md`](../../ghidra_analysis/sprite_container.md)
and [`../../ghidra_analysis/flx_file_format.md`](../../ghidra_analysis/flx_file_format.md)
for the engine-side reference.

## What is still out of scope

- Original names for game-only opcodes. The disassembler uses descriptive
  mnemonics. The native dispatch tables above give the operation associated
  with each numeric opcode.
- A native C++ port of the unpacker. The Phase 1 unpacker is intentionally
  a Python throwaway tool; a parallel MSVC C++ implementation will land
  when we build the proper toolchain.

## Verification samples shipped with this repo

- `tutorial.eap` and `tutorial.eapres` round-trip through `decompress_container`
  with their recorded `uncompressedSize` matching the inflated payload byte for byte.
- The PE overlay of `orig/bulanci.exe` (after offset `0xB6000`) decompresses with
  the same code path.
