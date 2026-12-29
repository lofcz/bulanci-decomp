// Shared by the standalone x86 image probe DLLs. Each probe links its own
// raster callbacks and supplies the allocator's runtime imports.
#ifndef BULANCI_IMAGE_PROBE_H
#define BULANCI_IMAGE_PROBE_H

#include "CDSRasterBlit.h"
#include "CDSAllocator.h"
#include "CDSMemoryException.h"
#include "CDSSimpleException.h"
#include "IDSStream.h"
#include <string.h>

short* CDSRasterBlit::alphaBlendTable;

namespace {
    uchar* imageBase;
    struct ImageSite {
        uint originalVA;
        void* address;
    };
    const ImageSite* imageSites;

    template<class T>
    T Original(uint address) {
        if (imageSites) {
            for (const ImageSite* site = imageSites; site->originalVA; ++site)
                if (site->originalVA == address)
                    return reinterpret_cast<T>(site->address);
            throw address;
        }
        return reinterpret_cast<T>(imageBase + (address - 0x400000));
    }

    void BindGame(uchar* base) {
        // The game installs the raster table during startup, after DLL load.
        imageBase = base;
        CDSRasterBlit::alphaBlendTable = *Original<short**>(0x4b84f8);
    }
}

extern "C" __declspec(dllexport) void __cdecl MapGameSites(uchar* base, const ImageSite* sites) {
    imageBase = base;
    imageSites = sites;
}

void CDSMemoryException::ThrowBadAlloc(uint bytes) {
    throw bytes;
}
void CDSSimpleException::Throw(Error code, GameText::Id index) {
    typedef void (__cdecl *Throw)(Error, GameText::Id);
    Original<Throw>(0x434c20)(code, index);
}

#endif
