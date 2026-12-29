#pragma once

#include "CDSAnim.h"

class CBulAnim : public CDSAnim {
    uchar team;
public:
    enum { ClassId = 0x815 };

    CBulAnim() {}
    CBulAnim(int x, int y, uchar slot) : CDSAnim(x, y, NULL, 0), team(slot) {
        EnableEvents(CDSEventRecord::Notify);
    }

    void ApplyTeamPalette(uchar color);
    virtual void OnEvent(ushort message, uint first, uint second);
    virtual ClassRegEntry* GetObjectClassTable();
    static void* __cdecl Create();
};
STATIC_ASSERT(sizeof(CBulAnim) == 0xd4);
