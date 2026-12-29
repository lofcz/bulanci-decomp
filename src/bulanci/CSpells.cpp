#include "CSpells.h"
#include "CDSClassRegistry.h"
#include "CDSApp.h"
#include "ViewRect.h"

// !FUNC 0x0047c260 BEGIN
ClassRegEntry spellsClass(0x80d, &DAT_004b830c, CSpells::CreateObject);
// !FUNC 0x0047c260 END

// !FUNC 0x0047e480 BEGIN
// VC8 generates the exit callback for spellsClass.
// !FUNC 0x0047e480 END

// !FUNC 0x00426da0 BEGIN
/* 426DA0-426E0F 0006F */
void CSpells::OnEvent(ushort message, uint value, uint extra) {
    switch (message) {
    case 0xee:
        if (static_cast<uchar>(value) == player) {
            spellMask |= 1u << (value >> 8);
            Invalidate(0, false);
        }
        break;
    case 0xef:
        if (static_cast<uchar>(value) == player) {
            spellMask &= ~(1u << (value >> 8));
            Invalidate(0, false);
        }
        break;
    default:
        CDSView::OnEvent(message, value, extra);
    }
}
// !FUNC 0x00426da0 END

// !FUNC 0x004274b0 BEGIN
/* 4274B0-4274B6 00006 */
char** CSpells::GetObjectClassTable() {
    return reinterpret_cast<char**>(&spellsClass);
}
// !FUNC 0x004274b0 END

// !FUNC 0x004278c0 BEGIN
/* 4278C0-4279EC 0012C */
void CSpells::Render() {
    if (!(spellMask & 7))
        return;

    IDSImage* target = static_cast<CDSApp*>(DAT_004b3b88)->GetBackBuffer();
    IDSImage* source = image;
    static ViewRect icons[] = {
        ViewRect(25, 0, 36, 14),
        ViewRect(0, 0, 11, 14),
        ViewRect(13, 0, 23, 14)
    };
    for (int i = 0; i < 3; ++i) {
        if (spellMask & (1u << i)) {
            const ViewRect& icon = icons[i];
            ViewRect destination = icon;
            destination.topLeft.x += screenBounds.left;
            destination.topLeft.y += screenBounds.top;
            destination.bottomRight.x += screenBounds.left;
            destination.bottomRight.y += screenBounds.top;
            target->BlitDispatch(reinterpret_cast<const RECT*>(&destination), source,
                                 reinterpret_cast<const RECT*>(&icon), 0);
        }
    }
}
// !FUNC 0x004278c0 END

// !FUNC 0x00427b10 BEGIN
/* 427B10-427B92 00082 */
void* CSpells::CreateObject() {
    return new CSpells;
}
// !FUNC 0x00427b10 END


// !FUNC 0x00427d40 BEGIN
/* 427D40-427E30 000F0 */
CSpells::CSpells(int x, int y, uchar playerIndex) : CDSBitmap(x, y, 0) {
    CDSRegisteredObject* loaded = static_cast<CDSApp*>(DAT_004b3b88)->resources->GetResource(0x1004e, 0);
    CDSImage::RasterRef icons(loaded);
    SetImage(icons.image);
    EnableEvents(0x200);
    spellMask = 0;
    player = playerIndex;
}
// !FUNC 0x00427d40 END

