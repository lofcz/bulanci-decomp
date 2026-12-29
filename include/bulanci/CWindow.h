#pragma once

#include "CDSView.h"
#include "ViewRect.h"
#include "IDSStream.h"

class CWindow : public CDSView {
protected:
    bool fillBackground;
    CDSReference<CDSObject> resource;
public:
    enum { ClassId = 0x7d8 };
    static ClassRegEntry classInfo;
    CWindow() {}

    virtual bool OnKeyDown(uchar key, bool systemKey);
    virtual ClassRegEntry* GetObjectClassTable();
    CWindow(ViewRect rect, bool paintBackground);
    virtual void Render();
    static void* __cdecl CreateObject();
    bool FocusSibling(bool forward);
};

STATIC_ASSERT(sizeof(CWindow) == 0x70);
