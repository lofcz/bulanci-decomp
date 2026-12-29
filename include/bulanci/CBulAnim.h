#pragma once

#include "CDSAnim.h"

class CBulAnim : public CDSAnim {
    uchar playerSlot;
public:
    enum { ClassId = 0x815 };
    static ClassRegEntry classInfo;

    CBulAnim() {}
    CBulAnim(int x, int y, uchar slot) : CDSAnim(x, y, NULL, 0), playerSlot(slot) {
        EnableEvents(CDSEventRecord::Notify);
    }

    void ApplyTeamPalette(uchar color);
    virtual void OnEvent(ushort message, uint first, uint second);
    virtual ClassRegEntry* GetObjectClassTable();
    static void* __cdecl CreateObject();
};
STATIC_ASSERT(sizeof(CBulAnim) == 0xd4);
