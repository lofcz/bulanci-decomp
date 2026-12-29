// Shared by the standalone x86 image probe DLLs. Each probe owns a
// separate set of game tables and supplies the allocator's runtime imports.
#ifndef BULANCI_IMAGE_PROBE_H
#define BULANCI_IMAGE_PROBE_H

#include "CDSRasterBlit.h"
#include "CDSAllocator.h"
#include "CDSMemoryException.h"
#include "CDSSimpleException.h"
#include "IDSStream.h"
#include <string.h>

extern "C" {
    void* DAT_004b84f8;
}

namespace CDSRasterBlit {
    Opaque* opaque[TableSize];
    Keyed* keyed[TableSize];
    Opacity* opacity[TableSize];
    Mask* mask[TableSize];
    MaskOpacity* maskOpacity[TableSize];
}

namespace {
    uchar* imageBase;

    template<class T>
    T Original(uint address) {
        return reinterpret_cast<T>(imageBase + (address - 0x400000));
    }

    template<class T, int N>
    void Bind(T (&table)[N], uint address) {
        memcpy(table, Original<const void*>(address), sizeof(table));
    }

    void BindGame(uchar* base) {
        if (imageBase == base)
            return;
        imageBase = base;
        DAT_004b84f8 = *Original<void**>(0x4b84f8);
        Bind(CDSRasterBlit::opaque, 0x4b08c8);
        Bind(CDSRasterBlit::keyed, 0x4b09c8);
        Bind(CDSRasterBlit::opacity, 0x4b0ac8);
        Bind(CDSRasterBlit::mask, 0x4b0bc8);
        Bind(CDSRasterBlit::maskOpacity, 0x4b0cc8);
    }
}

void CDSMemoryException::ThrowBadAlloc(uint bytes) {
    throw bytes;
}
void CDSSimpleException::CDSSimpleException_Throw(uint code, uint index) {
    typedef void (__cdecl *Throw)(uint, uint);
    Original<Throw>(0x434c20)(code, index);
}

#endif
