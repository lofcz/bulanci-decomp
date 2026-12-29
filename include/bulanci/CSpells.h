#pragma once

#include "CControls.h"

class CSpells : public CDSBitmap {
    uint spellMask;
    uchar playerSlot;
    CSpells() {}
public:
    enum { ClassId = 0x80d };
    static ClassRegEntry classInfo;

    virtual void OnEvent(ushort message, uint value, uint extra);
    virtual ClassRegEntry* GetObjectClassTable();
    virtual void Render();
    static void* CreateObject();

    CSpells(int x, int y, uchar playerIndex);
};
STATIC_ASSERT(sizeof(CSpells) == 0x80);
