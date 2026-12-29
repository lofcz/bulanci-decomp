#ifndef BULANCI_CSPELLS_H
#define BULANCI_CSPELLS_H

#include "CControls.h"

class CSpells : public CDSBitmap {
    uint spellMask;
    uchar playerSlot;
    CSpells() {}

public:
    enum { ClassId = 0x80d };

    // !DECL 0x00426da0 BEGIN
    virtual void OnEvent(ushort message, uint value, uint extra);
    // !DECL 0x00426da0 END
    // !DECL 0x004274b0 BEGIN
    virtual ClassRegEntry* GetObjectClassTable();
    // !DECL 0x004274b0 END
    // !DECL 0x004278c0 BEGIN
    virtual void Render();
    // !DECL 0x004278c0 END
    // !DECL 0x00427b10 BEGIN
    static void* CreateObject();
    // !DECL 0x00427b10 END

    // !DECL 0x00427d40 BEGIN
    CSpells(int x, int y, uchar playerIndex);
    // !DECL 0x00427d40 END
};
STATIC_ASSERT(sizeof(CSpells) == 0x80);

#endif
