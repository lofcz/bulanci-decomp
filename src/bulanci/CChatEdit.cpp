#include "CChatEdit.h"
#include "CColorSwitch.h"
#include "CGame.h"
#include "CChatList.h"

// !FUNC 0x0040b9f0 BEGIN
/* 40B9F0-40B9F6 00006 */
char** CChatEdit::GetObjectClassTable() {
    return reinterpret_cast<char**>(&DAT_004b35dc);
}
// !FUNC 0x0040b9f0 END

static inline ViewRect EditBounds(const RECT& rect) {
    ViewRect bounds;
    bounds.topLeft.x = rect.left;
    bounds.topLeft.y = rect.top;
    bounds.bottomRight.x = rect.right;
    bounds.bottomRight.y = rect.bottom;
    return bounds;
}

// !FUNC 0x0040ce50 BEGIN
CChatEdit::CChatEdit(const RECT& rect, CColorSwitch* selector, CChatList* list, CGame* session)
    : CEdit(EditBounds(rect), 120, 1, 0, 0x100af) {
    colorSwitch = selector;
    transcript = list;
    game = session;
}
// !FUNC 0x0040ce50 END

// !FUNC 0x0040cee0 BEGIN
/* 40CEE0-40D00E 0012E */
bool CChatEdit::CDSView_OnKeyDown(uchar key, bool repeat) {
    if (key == '\r' && !repeat) {
        if (text.Length()) {
            if (text.Compare(L"clearchat") == 0) {
                transcript->ClearContent();
                transcript->Invalidate(0, false);
            } else {
                uchar color = game->ChatColor();
                if (colorSwitch)
                    color += colorSwitch->Selected();
                game->SendChat(color, text, false);
            }
            CDsString empty;
            SetText(empty, true);
        }
        return true;
    }
    return CEdit::CDSView_OnKeyDown(key, repeat);
}
// !FUNC 0x0040cee0 END

inline CChatEdit::CChatEdit() {}

// !FUNC 0x0040eca0 BEGIN
/* 40ECA0-40ED1B 0007B */
CChatEdit* CChatEdit::Allocate() {
    return new CChatEdit;
}
// !FUNC 0x0040eca0 END

