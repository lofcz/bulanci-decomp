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
    DS_DECLARE_CLASS(0x7f8);

    virtual ClassRegEntry* GetObjectClassTable();
    CChatEdit(const RECT& rect, CColorSwitch* selector, CChatList* list, CGame* session);
    virtual bool OnKeyDown(uchar key, bool systemKey);
};

C_ASSERT(sizeof(CChatEdit) == 0xc4);
