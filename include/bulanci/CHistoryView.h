#pragma once

#include "CDSView.h"

class CHistoryView : public CDSView {
public:
    enum { ClassId = 0x80f };

    static void* __cdecl CreateObject();
    virtual void CDSApp_BroadcastSyntheticEventToChildren(ushort message, uint first, uint second);
    CHistoryView();
    virtual ClassRegEntry* GetObjectClassTable();
};
STATIC_ASSERT(sizeof(CHistoryView) == 0x68);
