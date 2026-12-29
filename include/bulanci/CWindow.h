#pragma once

#include "CDSView.h"
#include "ViewRect.h"
#include "IDSStream.h"

class CWindow : public CDSView {
protected:
    bool fillBackground;
    CDSReference<CDSObject> resource;

public:
    DS_DECLARE_CLASS(0x7d8);
    CWindow() {}

    virtual bool OnKeyDown(uchar key, bool systemKey);
    virtual ClassRegEntry* GetObjectClassTable();
    CWindow(ViewRect rect, bool paintBackground);
    virtual void Render();
    bool FocusSibling(bool forward);
};

C_ASSERT(sizeof(CWindow) == 0x70);
