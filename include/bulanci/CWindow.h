#pragma once

#include "CDSView.h"
#include "ViewRect.h"
#include "IDSStream.h"

class CWindow : public CDSView {
protected:
    bool fillBackground;
    CDSReference<CDSObject> resource;

public:
    DS_DECLARE_CLASS(CWindow);
    CWindow() {}

    virtual bool OnKeyDown(uchar key, bool systemKey);
    CWindow(ViewRect rect, bool paintBackground);
    virtual void Render();
    bool FocusSibling(bool forward);
};

C_ASSERT(sizeof(CWindow) == 0x70);
