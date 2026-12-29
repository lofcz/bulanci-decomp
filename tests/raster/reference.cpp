#include "Raster.h"

// The private DLL exposes one normalized call for the Frida frame probe.
#ifdef _WIN32
extern "C" __declspec(dllexport) int __cdecl Apply(unsigned index, const Raster::Job* job) {
    Raster::Kernel kernel = Raster::Lookup(index / 64, index % 64);
    if (!kernel)
        return 0;
    kernel(*job);
    return 1;
}
#else
#include <stdio.h>
#include <stdlib.h>

namespace {
using namespace Raster;

uint word(const uchar* bytes, int i) {
    return Pixel<BGRA32>::Read(bytes, i);
}

int signedWord(const uchar* bytes, int i) {
    const uint n = word(bytes, i);
    return n <= 0x7fffffffu ? int(n) : -1 - int(~n);
}

Rect rect(const uchar* bytes) {
    Rect area = {signedWord(bytes, 0), signedWord(bytes, 1),
                 signedWord(bytes, 2), signedWord(bytes, 3)};
    return area;
}

// Consume only the trusted records produced by vectors.py.
void run(uchar* record) {
    uint src[256], dst[256];
    for (int i = 0; i < 256; ++i) {
        src[i] = word(record, 528 + i);
        dst[i] = word(record, 784 + i);
    }
    const int pitch = signedWord(record, 15);
    const Job job = {
        rect(record), rect(record + 16), record + word(record, 9), record + word(record, 10),
        signedWord(record, 11), signedWord(record, 12), src, dst, word(record, 13),
        record + 4160 + (pitch < 0 ? -5 * pitch : 0), pitch, word(record, 14)
    };
    const uint slot = word(record, 8);
    Kernel kernel = Lookup(slot / 64, slot % 64);
    if (!kernel)
        abort();
    kernel(job);
}
}

int main() {
    for (unsigned mode = 0; mode < 5; ++mode) {
        for (unsigned slot = 0; slot < 64; ++slot) {
            const bool valid = slot / 8 < 7 && slot % 8 >= (mode ? 4u : 3u) && slot % 8 <= 6;
            if (bool(Raster::Lookup(mode, slot)) != valid)
                return 1;
        }
    }
    Raster::uchar record[4352];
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
