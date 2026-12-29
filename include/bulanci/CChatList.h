#pragma once

#include "CListBox.h"

class CGame;

class CChatList : public CListBox {
    CGame* game;
    CChatList() {}
public:
    enum { ClassId = 0x807 };
    static ClassRegEntry classInfo;

    void RecalculateHorizontalExtent();
    CChatList(const RECT& area, int itemWidth, CGame* session);
    virtual ClassRegEntry* GetObjectClassTable();
    virtual void OnEvent(ushort message, uint sender, uint data);
    static void* __cdecl CreateObject();
};
STATIC_ASSERT(sizeof(CChatList) == 0xe8);
