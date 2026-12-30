# BitmapSprite playback and rendering

The unpacker labels class 52 resources `BitmapSprite`. The engine
opens them as `CDSFlxFile` video sources. This reference follows a
track from its source to the frame image that reaches the screen.
See [FLX animation format](flx_file_format.md) for the byte layout.

## 1. Function reference

Addresses are virtual addresses in the 1.80 `orig/bulanci.exe`.

### 1.1 Factories & registration

| Address    | Symbol                 | Role                                                    |
|-----------:|------------------------|---------------------------------------------------------|
| `0x0047cdd0` | Class registration | Registers `CDSFlxFile::classInfo` at `0x004b7e08` with class ID 52 and factory `0x00432a50`. |
| `0x00432a50` | `CDSFlxFile::CreateObject` | Allocates 0x50 bytes with five vtable pointers and a reference count of one. |
| `0x0040eb30` | `CBulPicture::CreateObject` | Allocates a 0x470-byte view and initializes all 256 palette entries to `0xffffffff`. |

### 1.2 `CDSFlxFile` and its frame image

| Address    | Symbol                              | Role                                                       |
|-----------:|-------------------------------------|------------------------------------------------------------|
| `0x00432740` | `CDSFlxFile::DecodeRleColor`      | BRUN-style RLE → byte buffer (color or mask plane)         |
| `0x00432780` | `CDSFlxFile::DecodeDeltaColor`    | Skip-aware RLE delta → byte buffer                         |
| `0x004327e0` | `CDSFlxFile::DecodeCopyColor`     | `memcpy(dst, src, n)` → color plane                        |
| `0x00432800` | `CDSFlxFile::DecodePaletteBgr` | Relative skips and BGR triples into four-byte entries |
| `0x00432840` | `CDSFlxFile::ResetCursor`         | vtable: `*param = 0`                                       |
| `0x00432850` | `CDSFlxFile::DecodeRegionList`    | Parse ≤32 `(u8 kind, i16 x, i16 y)` records + broadcast    |
| `0x004328e0` | `CDSFlxFile::GetObjectClassTable` | Returns `&CDSFlxFile::classInfo` |
| `0x00432aa0` | `CDSFlxFile::ScalarDeletingDtor`  | `Destruct + maybe free(this)`                              |
| `0x00432ac0` | `CDSFlxFile::Deserialize` | Reads the 0x24-byte file header |
| `0x00432b60` | `CDSFlxFile::CloseStream` | Buffers all frames and releases the source stream |
| `0x00432be0` | `CDSFlxFile::CreateFrameImage` | Creates a packed `CDSImage`, sets its color key and returns its `IDSImage*` |
| `0x00432c60` | `CDSFlxFile::DecodeFrame`         | **The frame/chunk dispatcher.** See §3 for the state machine. |
| `0x00436e80` | `IDSImage::NotifyMove` | Broadcasts a position delta |
| `0x00436eb0` | `IDSImage::NotifyRegionList` | Broadcasts tagged points |
| `0x00436ef0` | `IDSImage::BroadcastFrameMarker` | Calls `ODSImage::OnFrameMarker` (slot 4) with a u16 ID |
| `0x00436ff0` | `IDSImage::AllocMaskPlane` | Allocates `width * height` bytes at image `+0x20` |
| `0x00437080` | `NotifyDirtyAll`                  | Build `RECT(0,0,w,h)` and fan out via `NotifyDirtyRect`    |
| `0x00436e40` | `NotifyDirtyRect`                 | Observer fan-out: call vtbl[0] on every observer with rect |

### 1.3 Render-side functions

| Address    | Symbol                          | Role                                                          |
|-----------:|---------------------------------|---------------------------------------------------------------|
| `0x004368d0` | `IDSImage::BlitDispatch` | Picks a kernel from the five tables in §1.4. |
| `0x0043f470` | `Blit::Blend` | Indexed1 to RGB565 with constant opacity. |
| `0x004414e0` | `Blit::BlendMask` | Indexed1 to RGB565 with a per-pixel mask. |
| `0x004360d0` | `IDSImage::GetPaletteEntries` | Returns the buffer base for palettes of 1–256 entries, otherwise null. |
| `0x004360f0` | `IDSImage::GetColorPlane` | Returns the pixel bytes following any palette (`4 * colorCount` bytes). |

### 1.4 Blit-kernel dispatch tables (data)

Each table uses `(src_format << 3) | dst_format` as the index. A row holds eight four-byte pointers. The dispatcher skips null entries.

| Address     | Symbol                  | Selected when                                                              |
|------------:|-------------------------|----------------------------------------------------------------------------|
| `0x004b08c8` | `CDSRasterBlit::opaque` | Opaque copy or conversion |
| `0x004b09c8` | `CDSRasterBlit::keyed` | Source color key |
| `0x004b0ac8` | `CDSRasterBlit::opacity` | Constant opacity |
| `0x004b0bc8` | `CDSRasterBlit::mask` | Per-pixel mask |
| `0x004b0cc8` | `CDSRasterBlit::maskOpacity` | Mask and constant opacity |

See §5 for selection order when several properties apply.

---

## 2. Struct layouts

### 2.1 Class ID 52 (`CDSFlxFile`, 0x50 bytes)

The resource holds the video format and encoded frame data. Its
[complete-object layout](flx_file_format.md#class-shape) is summarized
in §2.4. The player keeps a separate cursor for each track and owns
the decoded frame image described in §2.3.

### 2.2 `CBulPicture` (size 0x470 = 1136 bytes)

| Offset | Type                | Field                                                         |
|-------:|---------------------|---------------------------------------------------------------|
| `+0x00` | vtable*            | (4 vtables at `+0x00 / +0x04 / +0x10 / +0x18`)                |
| `+0x68` | `CDSImage::RasterRef` | Reference to the source image |
| `+0x6c..+0x46b` | `u32[256]` | Player palette, initially filled with `0xffffffff` |
| `+0x46c` | `u8` | Player slot |
| `+0x46d` | `u8` | Opacity (`0xff` leaves the image opacity unchanged) |

[`CBulPicture::Render`](../../src/bulanci/CBulPicture.cpp) at `0x0040b050`
always sets `OverridePalette` (8). When opacity is below 255, it also
sets `OverrideOpacity` (4) and repeats the byte across all three color
channels. This view has its own palette, separate from the FLX decoder.

### 2.3 Frame image (`IDSImage`)

`CreateFrameImage` calls the `CDSImage` constructor at `0x00425620`.
Offsets here are relative to the `IDSImage*` passed to `DecodeFrame`,
four bytes into the 0x60-byte `CDSImage`.

| Offset | Type    | Field                                                                                  |
|-------:|---------|----------------------------------------------------------------------------------------|
| `+0x04` | `i32` | Width in pixels |
| `+0x08` | `i32` | Height in pixels |
| `+0x0c` | `u32`  | pixel-format code (used as row index into blit dispatch tables)                        |
| `+0x10` | `u32`  | stride / pitch (passed to blit kernels)                                                |
| `+0x14` | `i32` | Source color key, initialized from the FLX header (`-1` disables the key) |
| `+0x18` | `u8` | Opacity, initially 255 and updated by tag `0x0d` |
| `+0x1c` | `CDSHeapBuffer` | Palette followed by packed pixel rows for Indexed8 |
| `+0x20` | `CDSHeapBuffer` | Mask allocated on demand by tag `0x0e` and updated in place by `0x0f` |
| `+0x24` | `CDSRect` | Clip rectangle |
| `+0x34` | `i32` | Palette entry count (256 for Indexed8) |
| `+0x38` | `void**`| observer array base                                                                   |
| `+0x40` | `u32`  | observer count                                                                         |

### 2.4 `CDSFlxFile` outer layout

| Offset | Field |
|---:|---|
| `+0x00` | `CDSObject` vtable at `0x004872d0` |
| `+0x04` | `IDSVideoSource` vtable at `0x004872a4`. Zero-based slots 7, 8 and 9 are `DecodeFrame`, `ReleaseCursor` and `CreateFrameImage`. |
| `+0x08..+0x1b` | `format` (width, height, pixel format, duration in ms, timed frame count) |
| `+0x1c` | `IDSReferenced` vtable at `0x00487290` |
| `+0x20` | Reference count |
| `+0x24` | `IDSStreamable` vtable at `0x00487274` (`Deserialize` in slot 4) |
| `+0x28` | `IDSResource` vtable at `0x0048725c` |
| `+0x2c` | `CDSResInfo* info` |
| `+0x30..+0x37` | `frameDataStart`, the stream position after the file header |
| `+0x38` | `stream`, the retained source stream |
| `+0x3c` | `frameData`, one streamed frame or the entire buffered body |
| `+0x40` | `loopResumeOffset` relative to the first frame |
| `+0x44` | `frameDataSize` (file size minus 0x24) |
| `+0x48` | `maxFrameSize` for the streaming buffer |
| `+0x4c` | `colorKey` copied to a new frame image |

---

## 3. `DecodeFrame` state machine

```text
void CDSFlxFile::DecodeFrame(this, CursorHandle& cursor, IDSImage* consumer)
    if stream:
        frame_base = read_frame_at(frameDataStart + cursor)
    else:
        frame_base = frameData + cursor
    cursor_in = cursor
    frame_size  = u32 @ frame_base                 ; bytes incl. 5-byte header
    n_inner     = u8  @ frame_base + 4             ; inner-chunk count
    dirty       = false
    chunk_pos   = frame_base + 5
    for i in 0..n_inner-1:
        size  = u32 @ chunk_pos                    ; chunk total bytes incl. header
        tag   = u8  @ chunk_pos + 4
        body  = chunk_pos + 5
        n     = size - 5
        switch tag:                                ; see §3.1
            0  : DecodeRleColor(n, body, GetColorPlane(consumer));      dirty = true
            4  : DecodeDeltaColor(n, body, GetColorPlane(consumer));    dirty = true
            8  : DecodeCopyColor(n, body, GetColorPlane(consumer));     dirty = true
            9  : DecodePaletteBgr(n, body, GetPaletteEntries(consumer)); dirty = true
            10 : NotifyMove(consumer, Point(i16 @ body, i16 @ (body + 2)))
            11 : DecodeRegionList(n, body, consumer)
            12 : BroadcastFrameMarker(consumer, u16 @ body)
            13 : consumer->opacity = body[0]; dirty = true
            14 : if !consumer->mask: AllocMaskPlane(consumer)
                 DecodeRleColor(n, body, consumer->mask);              dirty = true
            15 : DecodeDeltaColor(n, body, consumer->mask);            dirty = true
        chunk_pos += size
    if dirty: NotifyDirtyAll(consumer)
    if cursor_in == cursor:
        cursor += frame_size
        if cursor >= frameDataSize: cursor = loopResumeOffset
```

The 130 master-pack clips contain 2,695 stored frames, including
ring frames. The inner-opcode histogram is
`{0x00:538, 0x04:1581, 0x09:311, 0x0a:315, 0x0b:107, 0x0c:58, 0x0d:6, 0x0e:230, 0x0f:315}`.

### 3.1 Opcode summary

| Tag  | Symbol               | Target                  | Source ref           |
|-----:|----------------------|-------------------------|----------------------|
| `0x00` | `DecodeRleColor`   | color plane after palette | FLI BRUN (id 15) shape |
| `0x04` | `DecodeDeltaColor` | color plane             | FLI LC (id 12) shape; tag renumbered |
| `0x08` | `DecodeCopyColor`  | color plane             | `memcpy` (FLI COPY shape) |
| `0x09` | `DecodePaletteBgr` | palette buffer | relative skip, count minus one, BGR triples |
| `0x0A` | (inline)           | `NotifyMove`            | sub-image position broadcast |
| `0x0B` | `DecodeRegionList` | observer broadcast | tagged points (up to 32 records) |
| `0x0C` | (inline) | `BroadcastFrameMarker` | `u16` marker ID |
| `0x0D` | (inline) | `consumer+0x18` (u8) | global opacity |
| `0x0E` | `DecodeRleColor`   | mask plane (`+0x20`)    | (alloc on demand) |
| `0x0F` | `DecodeDeltaColor` | mask plane              | |

---

## 4. Decoder algorithms (pseudocode mirrors of Ghidra)

### 4.1 `DecodeRleColor` @ `0x00432740`

```text
while src < end:
    N = i8(read u8)
    if N == 0:        count = u16(read); v = u8(read); emit (count + 1) * [v]
    elif 1 <= N <= 127: v = u8(read);                  emit (N + 1) * [v]
    else:             copy (-N) literal bytes verbatim
```

The `N == 0` long-run escape is a Bulanci extension over stock FLI BRUN.

### 4.2 `DecodeDeltaColor` @ `0x00432780`

```text
while src < end:
    S = u8(read)
    if S == 0xFF: skip = u16(read)
    else        : skip = S
    dst += skip
    N = i8(read u8)
    if N == 0:        continue                                ; no-op separator
    elif N == -128:   c = i16(read)
                      if c >= 0: emit (c + 1) * [u8(read)]
                      else     : copy (-c) literal bytes
    elif 1 <= N <= 127: emit (N + 1) * [u8(read)]
    else:             copy (-N) literal bytes
```

### 4.3 `DecodeCopyColor` @ `0x004327e0`

```text
memcpy(dst, src, n)
```

### 4.4 `DecodePaletteBgr` @ `0x00432800`

A single cursor walks the 256-entry palette across the chunk. The
first byte of each packet skips entries relative to the cursor.

```text
cursor = 0
while src < end:
    skip  = u8(read)
    count = u8(read) + 1
    cursor += skip
    repeat count:
        palette[cursor].B = u8(read)
        palette[cursor].G = u8(read)
        palette[cursor].R = u8(read)
        cursor += 1
```

The decoder advances by four bytes per entry, leaving the fourth
byte untouched.

Of the 130 master-pack clips, 89 contain tag 9 and 41 have no inline
palette. The latter all use color key 104. A supplied palette can come
from the game. For example, [`CScore`](../../src/bulanci/CScore.cpp)
builds the player's palette and passes it to `IDSAnim::SetTrack`
(`0x004391e0`). On initial bitmap binding, the animation sets the
image, copies any supplied palette through `IDSBitmap::SetPalette`
(`0x00439010`), then resets playback.

`CDSVideoPlayer::SetCurrentTrack` reuses the frame image across tracks
with matching dimensions and pixel format. Palette entries persist on
that image until overwritten. The unpacker's `paletteSource` and
`inheritedFrom` fields report its own pack-order preview heuristic.

### 4.5 `DecodeRegionList` @ `0x00432850`

Buffers `(u8 kind, i16 x, i16 y)` records on the stack (max 32) until
end of chunk, then fans them out via `NotifyRegionList @ 0x00436eb0`.
No count prefix — the chunk size bounds the loop.

---

## 5. Runtime transparency model

[`IDSImage::BlitDispatch`](../../src/bulanci/CDSImage.cpp) takes the
key, opacity, mask and palette from the source image, then applies
any `BlitOptions` overrides. For a normal blit it uses the first
available kernel for the format pair in this order.

1. With reduced opacity, zero skips the draw. Otherwise try
   `maskOpacity` if a mask exists, then `opacity`.
2. With a mask, try `mask`.
3. With a source color key other than `-1`, try `keyed`.
4. Try `opaque` and fall back to `BlitOpaqueFallback` if needed.

The 1.80 master pack contains 128 clips with a source key and two with
`-1`. Of the 128 keyed clips, 39 contain masks and three others set
opacity. All six tag `0x0d` packets in those three clips set opacity
to 100. Their source key remains 0. The remaining 86 keyed clips
use neither mask nor opacity packets.

---

## 6. Container header (0x24 bytes)

The nine little-endian 32-bit fields form one `FlxHeader`. The
unpacker's legacy eleven-word dump includes eight bytes from the
first frame. See [the file-to-object mapping](flx_file_format.md#file-layout).

| Offset | Field | Meaning |
|---:|---|---|
| `+0x00` | `totalSize` | File size including header |
| `+0x04` | `maxFrameSize` | Streaming buffer size in bytes |
| `+0x08` | `loopResumeOffset` | Offset of the frame to decode after the ring frame, relative to the start of frame 0 |
| `+0x0c` | `colorKey` | Source key (`-1` for no key) |
| `+0x10` | `dimensions.x` | Bitmap width in pixels |
| `+0x14` | `dimensions.y` | Bitmap height in pixels |
| `+0x18` | `pixelFormat` | `3` means Indexed8 |
| `+0x1c` | `durationMs` | Sequence duration in milliseconds |
| `+0x20` | `frameCount` | Timed frame count, excluding the extra ring frame |

Each of the 538 RLE color keyframes in the master pack decompresses
to exactly `dimensions.x * dimensions.y` bytes.

The manifest preserves the legacy field names but spells out the real
geometry as `bitmapWidth` / `bitmapHeight` under `decoded`.

---

## 7. Frame-stream layout

The first frame follows the file header immediately.

```
+0x00 .. +0x23   nine 32-bit file-header fields (totalSize..frameCount)
+0x24 .. +0x27   u32 frameSize
+0x28            u8  numInner
+0x29 ..         body of frame 0 (numInner inner chunks back-to-back)
                 ... frame 1, frame 2, ... each prefixed by
                 the same 5-byte (u32 frameSize, u8 numInner) header ...
EOF              reached exactly after the last frame's body
```

All 130 samples end exactly at EOF after `frameCount + 1` stored
frames. The 2,565 timed frames and 130 extra ring frames give the
following histogram for all 2,695 frames.

| `numInner` | frames | meaning                                                |
|-----------:|-------:|--------------------------------------------------------|
|   0        |   449  | empty frame — "reuse previous bitmap" hint             |
|   1        |  1365  | single-chunk frame (most common)                       |
|   2        |   624  | pixels + palette, etc.                                 |
|   3        |   194  | three-chunk frame                                       |
|   4        |    49  | rare                                                    |
|   5        |    14  | rare                                                    |

Empty frames are always exactly 5 bytes long.

### 7.1 Ring frame (FLI/FLC loop convention)

Unless a callback changed the cursor, `DecodeFrame` advances by
`frameSize`. At `frameDataSize` it resumes at `loopResumeOffset`.
In all 130 clips that offset equals the first frame's size, so the
next decode starts at frame 1. An explicit reset starts at frame 0.

In all 130 clips, the last frame leaves the pixel indices equal to
those after the first frame. The palette can retain entries written
by intervening frames. Of the 130 ring frames, 62 are empty, 41 use
RLE color, 24 use delta color and three contain only move and opacity
packets.

---

## 8. Unpacker output

For every BitmapSprite, the unpacker writes (next to the raw payload
`res_*_52_BitmapSprite.bin`):

* `res_*_52_BitmapSprite.atlas.png` — horizontally-stacked RGBA atlas
  (one stripe per frame, ring frame dropped).
* `res_*_52_BitmapSprite.atlas.json` — sidecar with `frameWidth`,
  `frameHeight`, `frameCount`, `framesStored`, `paletteSource`,
  `transparencySource`, `maskPlanePresent`, a per-frame `frames[]`
  array (engine opcodes applied, optional `move` / `duration` /
  `hasRegions` / `setTransparent`), and `ringFrameIndex` / `ringFrame`
  when applicable.
* `res_*_52_BitmapSprite.atlas.gif` — looping GIF89a preview
  (per-frame local color tables for palette-cycle sprites; chroma
  slot marked transparent via GCE; infinite-loop Netscape extension).

The unpacker uses `transparencySource` to describe its preview rules.
These labels are independent of the runtime blit selection in §5.

| Value         | Count | Method                                                                                  |
|---------------|------:|-----------------------------------------------------------------------------------------|
| `mask-plane`  | 39 | Uses the corner color and mask as a transparency heuristic. |
| `explicit`    | 3 | Legacy preview interprets the opacity byte as a palette index. |
| `perimeter`   | 86 | Infers a key from the most common perimeter color. |
| `none`        |  2    | Perimeter has no dominant RGB across frames — content fills the bitmap. Leave opaque.   |

The chroma-key and mask-plane paths reserve an unused palette slot
per sprite and remap transparent pixels to that slot (PNG `tRNS` /
GIF GCE transparent index).

---

## 9. Master-pack coverage

The dispatch table supports tag `0x08` (raw color copy), though none
of the 130 clips uses it. All 107 tagged points use ID 0, and the 58
frame markers use IDs 0–3. The decoder passes these identifiers to
observers without assigning a duration or rectangle to them.

---

## 10. Reproducing the empirical survey

Helper scripts under `tools/bulanci_unpack/`:

```bash
# Dump the first 11 u32s of every BitmapSprite + per-field histograms.
python tools/bulanci_unpack/inspect_sprite_headers.py unpacked/overlay

# Print the legacy 44-byte dump and per-frame inventory.
python tools/bulanci_unpack/dump_chunk_bodies.py 65716

# Check structural invariants under the unpacker's legacy field names.
python tools/bulanci_unpack/check_sprite_manifest.py unpacked/overlay

# End-to-end regression of the production pixel decoders against all
# 130 master-pack BitmapSprites.
python tools/bulanci_unpack/proto_decoder.py
```

Empirical totals (master pack):

* 130/130 samples use Indexed8, match the record size, resume at
  frame 1 and store one ring frame beyond the timed frame count.
* 538 keyframe RLE chunks, all decode to `bitmapWidth * bitmapHeight` bytes.
* 1581 delta chunks, all consume their body cleanly.
* 311 palette chunks, all within the 256-entry palette.
* 44 samples have different values for `maxFrameSize` and `loopResumeOffset`.
* 130/130 sprites produce an atlas PNG + JSON sidecar + animated GIF.
