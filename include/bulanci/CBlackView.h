#ifndef BULANCI_CBLACKVIEW_H
#define BULANCI_CBLACKVIEW_H

#include "CDSView.h"
#include "CDSRasterBlit.h"

class CBlackView : public CDSView {
    uint opacity;
    CBlackView() : opacity(CDSRasterBlit::FullOpacity) {}

public:
    enum { ClassId = 0x7fa };

    explicit CBlackView(const RECT& rectangle)
        : CDSView(rectangle), opacity(CDSRasterBlit::FullOpacity) {}

    void SetOpacity(uint value) {
        opacity = value;
        Invalidate(0, false);
    }
    // !DECL 0x00403520 BEGIN
    virtual ClassRegEntry* GetObjectClassTable();
    // !DECL 0x00403520 END
    // !DECL 0x00404590 BEGIN
    virtual void Render();
    // !DECL 0x00404590 END
    // !DECL 0x00404e00 BEGIN
    static void* __cdecl CreateObject();
    // !DECL 0x00404e00 END
};
STATIC_ASSERT(sizeof(CBlackView) == 0x6c);

#endif
