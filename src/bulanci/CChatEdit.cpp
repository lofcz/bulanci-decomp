#include "CChatEdit.h"
#include "CColorSwitch.h"
#include "CGame.h"
#include "CChatList.h"
#include "CDSClassRegistry.h"

ClassRegEntry chatEditClass(CChatEdit::ClassId, &editClass, CChatEdit::Allocate);

ClassRegEntry* CChatEdit::GetObjectClassTable() {
    return &chatEditClass;
}

CChatEdit::CChatEdit(const RECT& rect, CColorSwitch* selector, CChatList* list, CGame* session)
    : CEdit(rect, MaxMessageLength, 1, CDSFont::TextStyle::Left, CStaticText::DefaultFont),
      colorSwitch(selector), transcript(list), game(session) {}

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

inline CChatEdit::CChatEdit() {}

void* __cdecl CChatEdit::Allocate() {
    return new CChatEdit;
}
