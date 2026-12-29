#pragma once

#include "CEdit.h"

class CChatList;
class CColorSwitch;
class CGame;

class CChatEdit : public CEdit {
    enum { MaxMessageLength = 120 };
    CColorSwitch* colorSwitch;
    CChatList* transcript;
    CGame* game;
    CChatEdit();
public:
    enum { ClassId = 0x7f8 };
    static ClassRegEntry classInfo;

    virtual ClassRegEntry* GetObjectClassTable();
    CChatEdit(const RECT& rect, CColorSwitch* selector, CChatList* list, CGame* session);
    virtual bool OnKeyDown(uchar key, bool systemKey);
    static void* __cdecl CreateObject();
};

STATIC_ASSERT(sizeof(CChatEdit) == 0xc4);
