#pragma once

#include "CDSView.h"
#include "ViewRect.h"

class CProgressBar : public CDSView {
    enum { BorderWidth = 1, FillColor = 0xa0a0a0 };
    int total;
    int current;
public:
    enum { ClassId = 0x7fd };
    static ClassRegEntry classInfo;

    CProgressBar() {}
    void StoreAndInvalidate(uint value, uint maximum);
    virtual ClassRegEntry* GetObjectClassTable();
    virtual void Render();
    static void* CreateObject();
    CProgressBar(ViewRect area);
};
STATIC_ASSERT(sizeof(CProgressBar) == 0x70);
