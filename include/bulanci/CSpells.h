#pragma once

#include "CControls.h"

class CSpells : public CDSBitmap {
    uint spellMask;
    uchar playerSlot;
    CSpells() {}

public:
    DS_DECLARE_CLASS(0x80d);

    virtual void OnEvent(ushort message, uint value, uint extra);
    virtual ClassRegEntry* GetObjectClassTable();
    virtual void Render();

    CSpells(int x, int y, uchar playerIndex);
};
C_ASSERT(sizeof(CSpells) == 0x80);
