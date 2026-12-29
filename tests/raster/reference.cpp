#include "CDSRasterBlit.h"

using namespace CDSRasterBlit;

#ifdef _WIN32
#include "CDSImage.h"
#include "CDSMemoryException.h"
#include "CDSSimpleException.h"
#include <string.h>

// The original x86 blend loops use the table initialized by CDSApp.
short* CDSRasterBlit::alphaBlendTable;

extern "C" __declspec(dllexport) void __cdecl UseBlendTable(short* table) {
    CDSRasterBlit::alphaBlendTable = table;
}

void CDSMemoryException::ThrowBadAlloc(uint bytes) { throw bytes; }
void CDSSimpleException::Throw(Error code, GameText::Id) { throw static_cast<uint>(code); }

typedef IDSImage::BlitOptions BlitOptions;
typedef void (__thiscall *RetailBlit)(IDSImage*, const RECT*, IDSImage*, const RECT*, const BlitOptions*);

static void seed(CDSImage& image) {
    for (uint i = 0; i < image.ComputeAllocationSize(); ++i)
        image.pixels.get()[i] = static_cast<uchar>(i * 43 + i / 3);
}

// A positive case must change the reference image before we compare outputs.
static bool compareBlit(RetailBlit retail, CDSImage& target, const RECT* dst,
                        CDSImage& source, const RECT* src, const BlitOptions* options = 0,
                        bool changes = true) {
    CDSImage expected(target.dimensions, target.format, false);
    expected.SetClip(target.clip);
    const uint bytes = target.ComputeAllocationSize();
    memcpy(expected.pixels.get(), target.pixels.get(), bytes);
    // A self-blit reads earlier writes in the same plane, including whole
    // rows that already moved. Give both dispatchers identical aliasing.
    retail(&expected, dst, &source == &target ? &expected : &source, src, options);
    if ((memcmp(expected.pixels.get(), target.pixels.get(), bytes) != 0) != changes)
        return false;
    target.BlitDispatch(dst, &source, src, options);
    return !memcmp(expected.pixels.get(), target.pixels.get(), bytes);
}

// Use the engine's constructor, allocator, palette layout, mask and destructor.
// Keep the last destination pixel outside the run for the 4-bit to BGR24 spill.
extern "C" __declspec(dllexport) int __cdecl CompareImages(RetailBlit retail) {
    const IDSImage::Point size(31, 9);
    const RECT dst = {2, 1, 29, 8}, src = {1, 2, 28, 9};
    int cases = 0;
    for (int s = Indexed1; s < InvalidFormat; ++s) {
        CDSImage source(size, static_cast<Format>(s), false);
        seed(source);
        for (int d = Indexed1; d < InvalidFormat; ++d) {
            const Format destinationFormat = static_cast<Format>(d);
            CDSImage expected(size, destinationFormat, false), actual(size, destinationFormat, false);
            const uint bytes = expected.ComputeAllocationSize();
            for (int mode = 0; mode < 6; ++mode) {
                if (d < RGB565 && mode != 0 && mode != 5)
                    continue;
                for (uint i = 0; i < bytes; ++i)
                    expected.pixels.get()[i] = static_cast<uchar>(i * 31 + i / 7);
                memcpy(actual.pixels.get(), expected.pixels.get(), bytes);
                const RECT clip = {4, 0, 27, 7};
                actual.SetClip(clip);
                expected.SetClip(clip);
                // Key, opacity, mask and forced fallback override flags.
                const uint flags[] = {
                    0, BlitOptions::OverrideKey,
                    BlitOptions::OverrideKey | BlitOptions::OverrideOpacity,
                    BlitOptions::OverrideKey | BlitOptions::OverrideMask,
                    BlitOptions::OverrideKey | BlitOptions::OverrideOpacity | BlitOptions::OverrideMask,
                    BlitOptions::ForceFallback
                };
                uchar maskPlane[31 * 9];
                for (int j = 0; j < source.GetMaskSize(); ++j)
                    maskPlane[j] = static_cast<uchar>(j * 17);
                BlitOptions options = {flags[mode], 0x757575, static_cast<int>(source.ReadPixel(4, 3)),
                                       maskPlane, 0};
                const BlitOptions* opt = mode ? &options : 0;
                retail(&expected, &dst, &source, &src, opt);
                actual.BlitDispatch(&dst, &source, &src, opt);
                if (memcmp(expected.pixels.get(), actual.pixels.get(), bytes))
                    return -1 - (mode * TableSize + s * FormatCount + d);
                ++cases;
            }
        }
    }

    // CBulPicture and CDSFont both supply their own palette.
    CDSImage screen(size, RGB565, false), picture(size, Indexed8, false), glyph(size, Indexed2, false);
    seed(screen);
    seed(picture);
    seed(glyph);
    uint colors[256];
    for (int i = 0; i < 256; ++i)
        colors[i] = (255 - i) * 0x10001 + i * 0x100;
    picture.colorKey = 0;
    glyph.colorKey = 3;
    const RECT offset = {-3, -2, 28, 7};
    const RECT character = {3, 1, 14, 7}, label = {-2, 0, 9, 6};
    BlitOptions options = {BlitOptions::OverridePalette, 0x757575, 0, 0, colors};
    if (!compareBlit(retail, screen, &offset, picture, 0, &options)) return -401;
    options.flags |= BlitOptions::OverrideOpacity;
    seed(screen);
    if (!compareBlit(retail, screen, &offset, picture, 0, &options)) return -402;
    options.opacity = 0;
    if (!compareBlit(retail, screen, &offset, picture, 0, &options, false)) return -403;
    options.flags = BlitOptions::OverrideKey | BlitOptions::OverridePalette;
    if (!compareBlit(retail, screen, &label, glyph, &character, &options)) return -404;
    options.flags |= BlitOptions::OverrideOpacity;
    options.opacity = 0x204080;
    seed(screen);
    if (!compareBlit(retail, screen, &label, glyph, &character, &options)) return -405;

    // The poem strip clips in both coordinate systems and inherits its mask.
    CDSImage page(IDSImage::Point(31, 60), RGB565, false);
    CDSImage strip(IDSImage::Point(31, 40), RGB565, false);
    CDSImage canvas(IDSImage::Point(31, 44), RGB565, false);
    seed(page);
    seed(canvas);
    memset(strip.pixels.get(), 255, strip.ComputeAllocationSize());
    const RECT text = {0, -2, 31, 38}, scroll = {-3, 2, 28, 42};
    if (!compareBlit(retail, strip, 0, page, &text)) return -406;
    strip.colorKey = 0;
    strip.AllocMaskPlane();
    for (int j = 0; j < strip.GetMaskSize(); ++j)
        strip.mask.get()[j] = static_cast<uchar>(j * 17);
    const RECT stripClip = {2, 1, 30, 39}, canvasClip = {1, 0, 27, 42};
    strip.SetClip(stripClip);
    canvas.SetClip(canvasClip);
    if (!compareBlit(retail, canvas, &scroll, strip, 0)) return -407;

    // Disabled controls inherit opacity. Actors can supply their own instead.
    picture.opacity = 0x30;
    seed(screen);
    if (!compareBlit(retail, screen, &offset, picture, 0)) return -417;
    picture.opacity = 0;
    if (!compareBlit(retail, screen, &offset, picture, 0, 0, false)) return -418;
    const BlitOptions actor = {BlitOptions::OverrideOpacity, 0x303030, 0, 0, 0};
    seed(screen);
    if (!compareBlit(retail, screen, &offset, picture, 0, &actor)) return -419;
    picture.AllocMaskPlane();
    for (int j = 0; j < picture.GetMaskSize(); ++j)
        picture.mask.get()[j] = static_cast<uchar>(j * 17);
    seed(screen);
    if (!compareBlit(retail, screen, &offset, picture, 0, &actor)) return -420;

    // Save and restore one-pixel cursor strips at the edges of the screen.
    CDSImage row(IDSImage::Point(31, 1), RGB565, false);
    CDSImage column(IDSImage::Point(1, 9), RGB565, false);
    const RECT bottom = {0, 8, 31, 9}, right = {30, 0, 31, 9};
    memset(row.pixels.get(), 0, row.ComputeAllocationSize());
    memset(column.pixels.get(), 0, column.ComputeAllocationSize());
    if (!compareBlit(retail, row, 0, screen, &bottom)) return -408;
    if (!compareBlit(retail, column, 0, screen, &right)) return -409;
    memset(screen.pixels.get(), 0, screen.ComputeAllocationSize());
    if (!compareBlit(retail, screen, &bottom, row, 0)) return -410;
    if (!compareBlit(retail, screen, &right, column, 0)) return -411;

    CDSImage bitmap(size, BGRA32, false), converted(size, BGR24, false);
    seed(bitmap);
    seed(converted);
    if (!compareBlit(retail, converted, 0, bitmap, 0)) return -412;
    const RECT wide = {0, 0, 32, 9}, tall = {0, 0, 31, 10}, empty = {2, 1, 2, 7};
    if (!compareBlit(retail, screen, &wide, bitmap, 0, 0, false)) return -413;
    if (!compareBlit(retail, screen, &tall, bitmap, 0, 0, false)) return -414;
    if (!compareBlit(retail, screen, &empty, bitmap, &empty, 0, false)) return -415;
    // Dispatch rejects these before entering the nonempty raster loops.
    const RECT flat = {1, 4, 20, 4}, inverted = {1, 5, 20, 3};
    if (!compareBlit(retail, screen, &flat, bitmap, &flat, 0, false)) return -421;
    if (!compareBlit(retail, screen, &inverted, bitmap, &inverted, 0, false)) return -422;
    const RECT leftClip = {0, 0, 10, 9}, rightClip = {10, 0, 31, 9};
    bitmap.SetClip(leftClip);
    screen.SetClip(rightClip);
    if (!compareBlit(retail, screen, 0, bitmap, 0, 0, false)) return -416;
    // In-place vertical scrolling and its reverse, with one-pixel offsets
    // to exercise the short tail after a dword copy on 8-, 16- and 24-bit rows.
    const RECT upper = {0, 0, 29, 8}, lower = {1, 1, 30, 9};
    for (int format = Indexed8; format <= BGRA32; ++format) {
        CDSImage surface(size, static_cast<Format>(format), false);
        seed(surface);
        if (!compareBlit(retail, surface, &lower, surface, &upper)) return -423 - 2 * format;
        seed(surface);
        if (!compareBlit(retail, surface, &upper, surface, &lower)) return -424 - 2 * format;
        cases += 2;
    }
    return cases + 22;
}

extern "C" __declspec(dllexport) void __cdecl BlitImage(
    IDSImage* destination, const RECT* dst, IDSImage* source, const RECT* src, const BlitOptions* options) {
    destination->BlitDispatch(dst, source, src, options);
}

// Expose the compiled callback tables to the Frida harness.
extern "C" __declspec(dllexport) void* __cdecl GetTable(unsigned mode) {
    void* tables[] = {opaque, keyed, opacity, mask, maskOpacity};
    return mode < 5 ? tables[mode] : 0;
}
#else
#include <stdio.h>
#include <stdlib.h>

namespace {
uint word(const uchar* bytes, int i) {
    const uchar* p = bytes + i * 4;
    return p[0] | uint(p[1]) << 8 | uint(p[2]) << 16 | uint(p[3]) << 24;
}

int signedWord(const uchar* bytes, int i) {
    const uint n = word(bytes, i);
    return n <= 0x7fffffffu ? int(n) : -1 - int(~n);
}

RECT rect(const uchar* bytes) {
    RECT area = {signedWord(bytes, 0), signedWord(bytes, 1),
                 signedWord(bytes, 2), signedWord(bytes, 3)};
    return area;
}

// Consume only the trusted records produced by vectors.py.
void run(uchar* record) {
    uint palette[256], destinationPalette[256];
    for (int i = 0; i < 256; ++i) {
        palette[i] = word(record, 528 + i);
        destinationPalette[i] = word(record, 784 + i);
    }
    const RECT dst = rect(record), src = rect(record + 16);
    uchar* out = record + word(record, 9);
    const uchar* in = record + word(record, 10);
    const int sp = signedWord(record, 11), dp = signedWord(record, 12);
    const uint key = word(record, 13), alpha = word(record, 14);
    const int pitch = signedWord(record, 15);
    const uchar* plane = record + 4160 + (pitch < 0 ? -5 * pitch : 0);
    const uint index = word(record, 8);
    const uint i = index % TableSize;
    switch (index / TableSize) {
    case 0: opaque[i](&dst, &src, out, in, sp, dp, palette, destinationPalette); break;
    case 1: keyed[i](&dst, &src, out, in, sp, dp, palette, key); break;
    case 2: opacity[i](&dst, &src, out, in, sp, dp, palette, key, alpha); break;
    case 3: mask[i](&dst, &src, out, in, sp, dp, palette, key, plane, pitch); break;
    case 4: maskOpacity[i](&dst, &src, out, in, sp, dp, palette, key, plane, pitch, alpha); break;
    default: abort();
    }
}
}

int main() {
    for (unsigned i = 0; i < TableSize; ++i) {
        const unsigned dst = i % FormatCount;
        const bool direct = i / FormatCount < InvalidFormat && dst >= RGB565 && dst < InvalidFormat;
        const bool indexed = i / FormatCount < InvalidFormat && dst == Indexed8;
        if (bool(opaque[i]) != (direct || indexed) || bool(keyed[i]) != direct ||
            bool(opacity[i]) != direct || bool(mask[i]) != direct || bool(maskOpacity[i]) != direct)
            return 1;
    }
    uchar record[4352];
    while (const size_t n = fread(record, 1, sizeof(record), stdin)) {
        if (n != sizeof(record))
            return 2;
        run(record);
        if (fwrite(record, 1, sizeof(record), stdout) != sizeof(record))
            return 3;
    }
    return ferror(stdin) ? 4 : 0;
}
#endif
