# The Bulánci FLX animation container

Bulánci stores indexed animation in a 36-byte header followed by
frames. Each frame has a five-byte header and a sequence of typed
chunks. A chunk can update pixels, a palette, opacity or a mask, or
send an event to the image's subscribers.

The color and mask decoders use run-length and delta coding similar
to Autodesk FLI/FLC. Bulánci assigns its own meanings to the chunk
numbers. For example, tag 4 updates color pixels, tag 11 carries tagged
points and tag 15 updates the mask.

Addresses below are virtual addresses in the 1.80 `orig/bulanci.exe`.
Class ID 52 is `CDSFlxFile`. The unpacker calls this resource
`BitmapSprite`. See [the sprite reference](sprite_container.md) for
its playback and rendering paths.

### Terminology in older unpacker output

| sprite_container.md term            | FLX-level term (this file)                          |
|---|---|
| Legacy 0x2c-byte header dump | 0x24-byte FLX header + 8 bytes of frame 0 |
| "chunk" (`{0,1,2,3,4,5}` outer tags) | **frame** (its outer tag is the FLX `chunkCount`)    |
| "inner chunk" (`proto_decoder.py`)   | **FLX chunk** (its tag is the dispatcher key)        |
| Legacy `flags` | `frameCount`, the number of timed frames excluding the ring frame |

The 2,695 stored frames in the 1.80 master pack contain zero to five
chunks each. The 449 empty frames leave the previous image intact.

## File layout

```
+0x00 .. +0x23   nine little-endian 32-bit fields (Deserialize at 0x432ac0)
+0x24 ........   frame stream: back-to-back frames until EOF
```

[`CDSFlxFile::Deserialize`](../../src/bulanci/CDSFlxFile.cpp) reads
one `FlxHeader` (0x24 bytes) and saves the stream position immediately
after it as `frameDataStart` at object offset `+0x30`. Object offsets
here are relative to the complete `CDSFlxFile`.

| File offset | Object offset | Field |
|---:|---:|---|
| `+0x00` | `+0x44` | `totalSize` including header. The object stores `frameDataSize = totalSize - 0x24`. |
| `+0x04` | `+0x48` | `maxFrameSize` in bytes, used for the streaming buffer |
| `+0x08` | `+0x40` | `loopResumeOffset` in bytes relative to the first frame |
| `+0x0c` | `+0x4c` | Signed `colorKey` for newly created frame images (`-1` disables the key) |
| `+0x10` | `+0x08` | `format.dimensions.x` (width in pixels) |
| `+0x14` | `+0x0c` | `format.dimensions.y` (height in pixels) |
| `+0x18` | `+0x10` | `format.pixelFormat` (`3` means `CDSRasterBlit::Indexed8`) |
| `+0x1c` | `+0x14` | `format.durationMs` for the sequence |
| `+0x20` | `+0x18` | `format.frameCount` used for playback timing |

Each track has its own byte cursor. `ResetCursor` sets it to zero.
Unless a callback changed the cursor, `DecodeFrame` adds the current
frame size and wraps at `frameDataSize` to `loopResumeOffset`. All 130
master-pack clips store one extra ring frame and resume at frame 1
after it (zero-based).

## Frame layout

Each frame in the body is

```
+0x00  u32 frameSize     ; total bytes incl. this header
+0x04  u8  chunkCount    ; number of chunks immediately following
+0x05  u8[frameSize - 5] ; chunkCount back-to-back chunk records
```

The frame size includes the header. There is no frame signature.

## Chunk layout

```
+0x00  u32 chunkSize     ; total bytes incl. this header
+0x04  u8  tag           ; one of {0,4,8,9,10,11,12,13,14,15}
+0x05  u8[chunkSize - 5] ; body (decoder-specific; see table)
```

Compared to stock FLI/FLC's 6-byte chunk header (`u32 size; u16 type;`)
this saves one byte per chunk and limits the tag namespace to 256
values.

### Chunk dispatch table (CDSFlxFile::DecodeFrame @ `0x00432c60`)

| tag | name                | dst                          | decoder                  | rough FLI/FLC analogue |
|---:|---|---|---|---|
|  0  | RleColor            | `GetColorPlane()`           | `DecodeRleColor`         | FLI BRUN (id 15)        |
|  4  | DeltaColor          | `GetColorPlane()`           | `DecodeDeltaColor`       | FLI LC (id 12)          |
|  8  | CopyColor           | `GetColorPlane()`           | `DecodeCopyColor`        | FLI COPY (id 16)        |
|  9  | Palette             | `GetPaletteEntries()`       | `DecodePaletteBgr`       | relative palette update |
| 10  | Move                | (observer broadcast)         | inline                   | -- (sub-image position) |
| 11  | TaggedPoints        | (observer broadcast)         | `DecodeRegionList`       | -- (tagged positions)   |
| 12  | FrameMarker         | (observer broadcast)         | `BroadcastFrameMarker`   | -- (u16 marker ID)      |
| 13  | Opacity             | `IDSImage::opacity` (`+0x18`) | inline (u8)             | -- (global opacity)     |
| 14  | RleMask             | mask plane (`+0x20`, lazy)   | `DecodeRleColor`         | FLI BRUN (id 15)        |
| 15  | DeltaMask           | mask plane (`+0x20`)         | `DecodeDeltaColor`       | FLI LC (id 12)          |

Tags `0/4/8/9/13/14/15` set the dirty flag. After processing the frame,
the decoder calls `IDSImage::NotifyDirtyAll()` once if that flag is set.

Palette updates replace the first three bytes of each four-byte entry.
The first mask keyframe allocates a separate `width * height` byte plane
through `AllocMaskPlane` at `0x00436ff0`. Tag 12 carries a marker ID.
By default, `CDSVideoPlayer` computes frame delays from successive
values of `index * durationMs / frameCount`.

## Decoder algorithms

### `DecodeRleColor` @ `0x00432740` (tags 0, 14)

```text
end = src + n
while src < end:
    N = next u8 read as i8
    if N == 0     : 4-byte op: count = next u16; v = next u8; emit (count+1)*v
    if  1..127    : 2-byte op: v = next u8;                    emit (N+1)*v
    if -128..-1   : copy (-N) literal bytes verbatim
```

Stock FLI BRUN has no long-run escape; Bulanci added the `N==0` form
for runs longer than 128. This was already cross-verified against the
130-sample master pack via the regression script
`tools/bulanci_unpack/proto_decoder.py`, which re-runs
the production `_flxrle_decode` / `_flxdelta_apply` / `_flxpalette_apply`
implementations from `bulanci_unpack.py` and confirms every keyframe
chunk decompresses to exactly `bitmapWidth * bitmapHeight` bytes
(538/538 chunks across the pack).

### `DecodeDeltaColor` @ `0x00432780` (tags 4, 15)

Skip-aware delta packets, repeated to end of body:

```text
end = src + n
while src < end:
    S = next u8
    if S == 0xff : 3-byte skip: skip = next u16; dst += skip
    else         : 1-byte skip: dst += S
    N = next u8 read as i8
    if N == 0    : 1+0 (no-op separator)
    if N == -128 : 3-byte op: c = next i16;
                    if c >= 0: emit (c+1) copies of next u8
                    if c <  0: copy (-c) literal bytes
    if  1..127   : 2-byte op: emit (N+1) copies of next u8
    if -127..-1  : copy (-N) literal bytes
```

Same opcode polarity as `DecodeRleColor` but each packet is preceded
by a skip count and the long-run form uses a signed s16 (not u16) so
it can also encode "long literal run" via a negative count.

### `DecodeCopyColor` @ `0x004327e0` (tag 8)

Pure `msvcrt::memcpy(dst, src, n)`. Equivalent to FLI/FLC `FLI_COPY`.

### `DecodePaletteBgr` @ `0x00432800` (tag 9)

A single cursor walks the palette for the entire chunk. Each packet
advances it by a relative skip, then updates one to 256 entries.

```text
cursor = 0
while src < end:
    cursor += read_u8()
    countMinus1 = read_u8()
    repeat (countMinus1 + 1) times:
        palette[cursor].B = read_u8()
        palette[cursor].G = read_u8()
        palette[cursor].R = read_u8()
        cursor += 1
```

The fourth byte of each palette slot stays unchanged. Sprites 65748
and 65749 show why the cursor persists across packets. Resetting it
would overwrite earlier entries and erase their grayscale gradients.

In the 1.80 master pack, 89 of 130 clips contain palette updates. The
other 41 all specify color key 104, and 40 of those use indices in the
player tint range 112–151. [`CGame::ApplyPlayerTint`](../../src/bulanci/CGame.cpp)
builds that range around the selected color at index 127.
[`IDSAnim::SetTrack`](../../src/bulanci/IDSAnim.cpp) can install a supplied
palette on the initial bitmap before decoding. The unpacker's
`inheritedFrom` value describes a preview heuristic based on pack order.
The engine stores the palette on the frame image.

### `DecodeRegionList` @ `0x00432850` (tag 11)

Reads up to 32 packed `(u8 id, s16 x, s16 y)` points, bounded by the
chunk size. If there are any, `IDSImage::NotifyRegionList` at
`0x00436eb0` sends them to subscribers. All 107 records in the master
pack use ID 0. The decoder preserves the ID.

## Class shape

[`CDSFlxFile`](../../include/bulanci/CDSFlxFile.h) occupies 0x50 bytes.
The five vtable pointers below use complete-object offsets. Slot numbers
are zero-based.

| Offset | Vtable VA | Base | Slots |
|---:|---:|---|---|
| `+0x00` | `0x004872d0` | `CDSObject` | 0 `GetObjectClassTable`, 1 deleting destructor, 2 `ReleaseObject` |
| `+0x04` | `0x004872a4` | `IDSVideoSource` | 4 `CloseStream`, 5 `CreateCursor`, 6 `ResetCursor`, 7 `DecodeFrame`, 8 `ReleaseCursor`, 9 `CreateFrameImage` |
| `+0x1c` | `0x00487290` | `IDSReferenced` | Common interface slots only |
| `+0x24` | `0x00487274` | `IDSStreamable` | 4 `Deserialize`, 5 `Serialize` |
| `+0x28` | `0x0048725c` | `IDSResource` | 4 `RequiresSeparateStream` |

The four `IDSInterface` bases share slots 0–3 for `GetInterfaceTypeInfo`,
`GetOwner`, `ReleaseObject` and the deleting destructor. The resource
base holds a `CDSResInfo*` at `+0x2c`. The reference count is at `+0x20`.
See [File layout](#file-layout) for the header fields and their object offsets.

### Frame storage and ownership

With an open stream (`+0x38`), `DecodeFrame` seeks to
`frameDataStart + cursor` and reads one frame into `frameData`
(`+0x3c`), allocating `maxFrameSize` bytes on first use. `CloseStream`
loads the whole frame stream into that buffer and releases the stream.
Subsequent reads use `frameData + cursor`.

`CreateFrameImage` allocates a 0x60-byte `CDSImage` with packed rows,
copies the FLX color key to `IDSImage + 0x14` and returns the
`IDSImage*` at `CDSImage + 0x04`. At `0x00439eb0`,
[`CDSVideoPlayer::SetCurrentTrack`](../../src/bulanci/CDSVideoPlayer.cpp)
creates a frame on first use or when the dimensions or pixel format
change. Compatible tracks reuse the player's frame. The cursor stays
with the track. `IDSBitmap::SetImage` retains the image and subscribes
to notifications. See the [image layout](sprite_container.md#23-frame-image-idsimage).

## Renamed entry points

Selected decoder and image methods in 1.80

| Address    | Name                                | Role                                           |
|-----------:|-------------------------------------|------------------------------------------------|
| `0x00432740` | `CDSFlxFile::DecodeRleColor`      | BRUN-style RLE → color or mask plane           |
| `0x00432780` | `CDSFlxFile::DecodeDeltaColor`    | skip + RLE delta → color or mask plane         |
| `0x004327e0` | `CDSFlxFile::DecodeCopyColor`     | `memcpy` → color plane                          |
| `0x00432800` | `CDSFlxFile::DecodePaletteBgr`    | BGR triples into four-byte palette entries |
| `0x00432840` | `CDSFlxFile::ResetCursor`         | vtable slot: clear `*param`                     |
| `0x00432850` | `CDSFlxFile::DecodeRegionList`    | parse ≤32 `(u8,s16,s16)` + broadcast            |
| `0x004328e0` | `CDSFlxFile::GetObjectClassTable` | returns `&CDSFlxFile::classInfo` at `0x004b7e08` |
| `0x00432950` | `CDSFlxFile::ReleaseObject`       | releases a reference |
| `0x004329c0` | `CDSFlxFile::~CDSFlxFile`         | frees frame data and releases the stream |
| `0x00432aa0` | `CDSFlxFile::ScalarDeletingDtor`  | `Destruct + maybe free(this)`                   |
| `0x00432ac0` | `CDSFlxFile::Deserialize`         | reads the 36-byte file header |
| `0x00432b60` | `CDSFlxFile::CloseStream`         | buffers all frames and releases the stream |
| `0x00432be0` | `CDSFlxFile::CreateFrameImage`    | creates the packed decode target and sets its key |
| `0x00432c60` | `CDSFlxFile::DecodeFrame`         | **the chunk-stream dispatcher**                 |
| `0x00436e80` | `IDSImage::NotifyMove`            | broadcast position update to observers |
| `0x00436eb0` | `IDSImage::NotifyRegionList`      | broadcast tagged points to observers |
| `0x00436ff0` | `IDSImage::AllocMaskPlane`        | allocate `width * height` mask bytes |

Render-side helpers (consumer object & blit dispatch):

| Address    | Name                | Role                                                       |
|-----------:|---------------------|------------------------------------------------------------|
| `0x004360d0` | `GetPaletteEntries` | Returns the buffer base for palettes of 1–256 entries, otherwise null |
| `0x004360f0` | `GetColorPlane` | Returns pixel data after any palette (`4 * colorCount` bytes) |
| `0x00436e40` | `NotifyDirtyRect` | Observer fan-out: vtbl[0] of every observer with rect       |
| `0x00436ef0` | `BroadcastFrameMarker` | Calls `ODSImage::OnFrameMarker` (slot 4) with a u16 marker ID |
| `0x00437080` | `NotifyDirtyAll`  | Build `RECT(0,0,w,h)` and fan out via `NotifyDirtyRect`     |
| `0x004368d0` | `IDSImage::BlitDispatch` | Selects a kernel for the source and destination formats |
| `0x0043f470` | `Blit::Blend` | Constant-opacity blend |
| `0x004414e0` | `Blit::BlendMask` | Mask-plane blend |
| `0x0040eb30` | `CBulPicture::CreateObject` | Allocates a 0x470-byte view with its own palette |
| `0x0040b050` | `CBulPicture::Render` | Overrides the palette and optionally the opacity |

See [blit-kernel dispatch](sprite_container.md#14-blit-kernel-dispatch-tables-data)
for the five table addresses and [the transparency model](sprite_container.md#5-runtime-transparency-model)
for selection order.

Plate comments capturing the chunk parser, both RLE decoders, the
binding sequence, and the observer callbacks are written inline into
Ghidra (`set_plate_comment`), so the format is documented at each
function as well.
