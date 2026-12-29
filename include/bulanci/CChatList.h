#pragma once

#include "CListBox.h"

class CGame;

class CChatList : public CListBox {
    CGame* game;
    CChatList() {}

public:
    DS_DECLARE_CLASS(0x807);

    void RecalculateHorizontalExtent();
    CChatList(const RECT& area, int itemWidth, CGame* session);
    virtual ClassRegEntry* GetObjectClassTable();
    virtual void OnEvent(ushort message, uint sender, uint data);
};
C_ASSERT(sizeof(CChatList) == 0xe8);
