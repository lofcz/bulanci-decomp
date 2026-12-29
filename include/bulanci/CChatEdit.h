#ifndef _C_CHAT_EDIT
#define _C_CHAT_EDIT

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

    // !DECL 0x0040b9f0 BEGIN
    virtual ClassRegEntry* GetObjectClassTable();
    // !DECL 0x0040b9f0 END
    // !DECL 0x0040ce50 BEGIN
    CChatEdit(const RECT& rect, CColorSwitch* selector, CChatList* list, CGame* session);
    // !DECL 0x0040ce50 END
    // !DECL 0x0040cee0 BEGIN
    virtual bool CDSView_OnKeyDown(uchar key, bool systemKey);
    // !DECL 0x0040cee0 END
    // !DECL 0x0040eca0 BEGIN
    static void* __cdecl Allocate();
    // !DECL 0x0040eca0 END
};

STATIC_ASSERT(sizeof(CChatEdit) == 0xc4);
#endif
