#ifndef BULANCI_CBULANIM_H
#define BULANCI_CBULANIM_H

#include "CDSAnim.h"

class CBulAnim : public CDSAnim {
    uchar team;

public:
    enum { ClassId = 0x815 };

    CBulAnim() {}
    CBulAnim(int x, int y, uchar slot) : CDSAnim(x, y, NULL, 0), team(slot) {
        EnableEvents(CDSEventRecord::Notify);
    }

    // !DECL 0x0040afd0 BEGIN
    void ApplyTeamPalette(uchar color);
    // !DECL 0x0040afd0 END
    // !DECL 0x0040b020 BEGIN
    virtual void OnEvent(ushort message, uint first, uint second);
    // !DECL 0x0040b020 END
    // !DECL 0x0040b870 BEGIN
    virtual ClassRegEntry* GetObjectClassTable();
    // !DECL 0x0040b870 END
    // !DECL 0x0040eaa0 BEGIN
    static void* __cdecl Create();
    // !DECL 0x0040eaa0 END
};
STATIC_ASSERT(sizeof(CBulAnim) == 0xd4);

#endif
