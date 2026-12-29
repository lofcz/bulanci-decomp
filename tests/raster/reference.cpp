#include "CDSRasterBlit.h"

using namespace CDSRasterBlit;

#ifdef _WIN32
#include "CDSImage.h"
#include "CDSMemoryException.h"
#include "CDSSimpleException.h"
#include <string.h>

// The probe never uses the fill lookup table or error dialogs.
extern "C" {
    void* DAT_004b84f8;
}

void CDSMemoryException::ThrowBadAlloc(uint bytes) { throw bytes; }
void CDSSimpleException::CDSSimpleException_Throw(uint code, uint) { throw code; }

typedef void (__thiscall *RetailBlit)(IDSImage*, const RECT*, IDSImage*, const RECT*, const uint*);

// Use the engine's constructor, allocator, palette layout, mask and destructor.
// Keep the last destination pixel outside the run for the 4-bit to BGR24 spill.
extern "C" __declspec(dllexport) int __cdecl CompareImages(RetailBlit retail) {
    const IDSImage::Point size(31, 9);
    const RECT dst = {2, 1, 29, 8}, src = {1, 2, 28, 9};
    int cases = 0;
    for (int s = Indexed1; s < Unknown; ++s) {
        CDSImage source(size, s, false);
        for (uint i = 0; i < source.ComputeAllocationSize(); ++i)
            source.pixels.data[i] = static_cast<uchar>(i * 43 + i / 3);
        for (int d = Indexed1; d < Unknown; ++d) {
            CDSImage expected(size, d, false), actual(size, d, false);
            const uint bytes = expected.ComputeAllocationSize();
            for (int mode = 0; mode < 6; ++mode) {
                if (d < RGB565 && mode != 0 && mode != 5)
                    continue;
                for (uint i = 0; i < bytes; ++i)
                    expected.pixels.data[i] = static_cast<uchar>(i * 31 + i / 7);
                memcpy(actual.pixels.data, expected.pixels.data, bytes);
                const RECT clip = {4, 0, 27, 7};
                actual.SetClip(clip);
                expected.SetClip(clip);
                // Key, opacity, mask and forced fallback override flags.
                const uint flags[] = {0, 1, 5, 33, 37, 16};
                uchar maskPlane[31 * 9];
                for (int j = 0; j < source.GetMaskSize(); ++j)
                    maskPlane[j] = static_cast<uchar>(j * 17);
                uint options[] = {flags[mode], 0x757575, source.ReadPixel(4, 3),
                                  reinterpret_cast<uint>(maskPlane), 0};
                const uint* opt = mode ? options : 0;
                retail(&expected, &dst, &source, &src, opt);
                actual.BlitDispatch(&dst, &source, &src, opt);
                if (memcmp(expected.pixels.data, actual.pixels.data, bytes))
                    return -1 - (mode * TableSize + s * FormatCount + d);
                ++cases;
            }
        }
    }
    return cases;
}

extern "C" __declspec(dllexport) void __cdecl BlitImage(
    IDSImage* destination, const RECT* dst, IDSImage* source, const RECT* src, const uint* options) {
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
        const bool direct = i / FormatCount < Unknown && dst >= RGB565 && dst < Unknown;
        const bool indexed = i / FormatCount < Unknown && dst == Indexed8;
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
