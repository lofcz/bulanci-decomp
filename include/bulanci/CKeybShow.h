#pragma once

#include "CWindow.h"
#include "CDsString.h"

class CKeybShow : public CWindow {
    static const wchar_t* scanCodeNames[];
    static uchar localizedVirtualKeys[];
    static uchar localizedScanCodes[];
    static uint bindingLabelIndices[];
    static CDsString BindingLabel(uchar scanCode);

public:
    DS_DECLARE_CLASS(0x7e9);

    CKeybShow() {}
    explicit CKeybShow(uchar* bindings);
    virtual ClassRegEntry* GetObjectClassTable();
};
C_ASSERT(sizeof(CKeybShow) == 0x70);
