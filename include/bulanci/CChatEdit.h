#pragma once

#include "CEdit.h"

class CChatList;

class CChatEdit : public CEdit {
    enum { MaxMessageLength = 120 };
    CColorSwitch* colorSwitch;
    CChatList* transcript;
    CGame* game;
    CChatEdit();
public:
    enum { ClassId = 0x7f8 };

    virtual ClassRegEntry* GetObjectClassTable();
    CChatEdit(const RECT& rect, CColorSwitch* selector, CChatList* list, CGame* session);
    virtual bool CDSView_OnKeyDown(uchar key, bool systemKey);
    static void* __cdecl Allocate();
};

STATIC_ASSERT(sizeof(CChatEdit) == 0xc4);
