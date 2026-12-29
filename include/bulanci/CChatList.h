#ifndef _C_CHAT_LIST
#define _C_CHAT_LIST

#include "CListBox.h"

class CChatList : public CListBox {
    CGame* game;
    CChatList() {}

public:
    enum { ClassId = 0x807 };

    // !DECL 0x00405ea0 BEGIN
    void RecalculateHorizontalExtent();
    // !DECL 0x00405ea0 END
    // !DECL 0x0040d010 BEGIN
    CChatList(const RECT& area, int itemWidth, CGame* session);
    // !DECL 0x0040d010 END
    // !DECL 0x0040d090 BEGIN
    virtual ClassRegEntry* GetObjectClassTable();
    // !DECL 0x0040d090 END
    // !DECL 0x0040d0b0 BEGIN
    virtual void OnEvent(ushort message, uint sender, uint data);
    // !DECL 0x0040d0b0 END
    // !DECL 0x0040ff20 BEGIN
    static void* __cdecl Allocate();
    // !DECL 0x0040ff20 END
};
STATIC_ASSERT(sizeof(CChatList) == 0xe8);

#endif
