#include "CChatEdit.h"
#include "CColorSwitch.h"
#include "CGame.h"
#include "CChatList.h"
#include "CDSClassRegistry.h"

// !FUNC 0x0047b7a0 BEGIN
ClassRegEntry chatEditClass(CChatEdit::ClassId, &editClass, CChatEdit::Allocate);
// !FUNC 0x0047b7a0 END

// !FUNC 0x0047e0d0 BEGIN
// !FUNC 0x0047e0d0 END

// !FUNC 0x0040b9f0 BEGIN
ClassRegEntry* CChatEdit::GetObjectClassTable() {
    return &chatEditClass;
}
// !FUNC 0x0040b9f0 END

// !FUNC 0x0040ce50 BEGIN
CChatEdit::CChatEdit(const RECT& rect, CColorSwitch* selector, CChatList* list, CGame* session)
    : CEdit(rect, MaxMessageLength, 1, CDSFont::TextStyle::Left, CStaticText::DefaultFont),
      colorSwitch(selector), transcript(list), game(session) {}
// !FUNC 0x0040ce50 END

// !FUNC 0x0040cee0 BEGIN
bool CChatEdit::CDSView_OnKeyDown(uchar key, bool systemKey) {
    if (key == VK_RETURN && !systemKey) {
        if (text.Length()) {
            if (text.Compare(L"clearchat") == 0) {
                transcript->ClearContent();
                transcript->Invalidate(0, false);
            } else {
                uchar player = game->FirstLocalPlayer();
                if (colorSwitch)
                    player += colorSwitch->Selected();
                game->SendChat(player, text, 0);
            }
            CDsString empty;
            SetText(empty, true);
        }
        return true;
    }
    return CEdit::CDSView_OnKeyDown(key, systemKey);
}
// !FUNC 0x0040cee0 END

inline CChatEdit::CChatEdit() {}

// !FUNC 0x0040eca0 BEGIN
void* __cdecl CChatEdit::Allocate() {
    return new CChatEdit;
}
// !FUNC 0x0040eca0 END

