#pragma once

#include "CDSAnim.h"

class CBulAnim : public CDSAnim {
    uchar playerSlot;

public:
    DS_DECLARE_CLASS(0x815);

    CBulAnim() {}
    CBulAnim(int x, int y, uchar slot) : CDSAnim(x, y, NULL, 0), playerSlot(slot) {
        EnableEvents(CDSEventRecord::Notify);
    }

    void ApplyTeamPalette(uchar color);
    virtual void OnEvent(ushort message, uint first, uint second);
    virtual ClassRegEntry* GetObjectClassTable();
};
C_ASSERT(sizeof(CBulAnim) == 0xd4);
