#pragma once

#include "CDSView.h"

class CHelpView : public CDSView {
public:
    enum { ClassId = 0x81d };
    static ClassRegEntry classInfo;

    virtual void OnCommand(ushort message, uint first, uint second);
    CHelpView();
    virtual ClassRegEntry* GetObjectClassTable();
    static void* __cdecl CreateObject();
};
STATIC_ASSERT(sizeof(CHelpView) == 0x68);
