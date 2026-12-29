#pragma once

#include "CDSView.h"

class CHelpView : public CDSView {
public:
    enum { ClassId = 0x81d };

    virtual void CDSApp_RouteSyntheticCloseEvent(ushort message, uint first, uint second);
    CHelpView();
    virtual ClassRegEntry* GetObjectClassTable();
    static void* __cdecl CreateObject();
};
STATIC_ASSERT(sizeof(CHelpView) == 0x68);
