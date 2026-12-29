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
    enum { ClassId = 0x7e9 };
    static ClassRegEntry classInfo;

    CKeybShow() {}
    explicit CKeybShow(uchar* bindings);
    virtual ClassRegEntry* GetObjectClassTable();
    static void* CreateObject();
};
STATIC_ASSERT(sizeof(CKeybShow) == 0x70);
