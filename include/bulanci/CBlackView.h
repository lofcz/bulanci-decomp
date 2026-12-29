#pragma once

#include "CDSView.h"
#include "CDSRasterBlit.h"

class CBlackView : public CDSView {
    uint opacity;
    CBlackView() : opacity(CDSRasterBlit::FullOpacity) {}
public:
    enum { ClassId = 0x7fa };
    static ClassRegEntry classInfo;

    explicit CBlackView(const RECT& rectangle)
        : CDSView(rectangle), opacity(CDSRasterBlit::FullOpacity) {}

    void SetOpacity(uint value) {
        opacity = value;
        Invalidate(0, false);
    }
    virtual ClassRegEntry* GetObjectClassTable();
    virtual void Render();
    static void* __cdecl CreateObject();
};
STATIC_ASSERT(sizeof(CBlackView) == 0x6c);
