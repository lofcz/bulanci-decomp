#pragma once

#include "CDSView.h"
#include "CDSRasterBlit.h"

class CBlackView : public CDSView {
    uint opacity;
    CBlackView() : opacity(CDSRasterBlit::FullOpacity) {}

public:
    DS_DECLARE_CLASS(0x7fa);

    explicit CBlackView(const RECT& rectangle) : CDSView(rectangle), opacity(CDSRasterBlit::FullOpacity) {}

    void SetOpacity(uint value) {
        opacity = value;
        Invalidate(0, false);
    }
    virtual ClassRegEntry* GetObjectClassTable();
    virtual void Render();
};
C_ASSERT(sizeof(CBlackView) == 0x6c);
