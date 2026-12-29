#include "CSpells.h"
#include "CDSClassRegistry.h"
#include "CDSApp.h"
#include "ViewRect.h"
#include "GameEvent.h"

// !FUNC 0x0047c260 BEGIN
ClassRegEntry spellsClass(CSpells::ClassId, &DAT_004b830c, CSpells::CreateObject);
// !FUNC 0x0047c260 END

// !FUNC 0x0047e480 BEGIN
// !FUNC 0x0047e480 END

// !FUNC 0x00426da0 BEGIN
void CSpells::OnEvent(ushort message, uint value, uint extra) {
    switch (message) {
    case GameEvent::StartBonus:
        if (static_cast<uchar>(value) == playerSlot) {
            spellMask |= 1u << (value >> 8);
            Invalidate(NULL, false);
        }
        break;
    case GameEvent::EndBonus:
        if (static_cast<uchar>(value) == playerSlot) {
            spellMask &= ~(1u << (value >> 8));
            Invalidate(NULL, false);
        }
        break;
    default:
        CDSView::OnEvent(message, value, extra);
    }
}
// !FUNC 0x00426da0 END

// !FUNC 0x004274b0 BEGIN
ClassRegEntry* CSpells::GetObjectClassTable() {
    return &spellsClass;
}
// !FUNC 0x004274b0 END

// !FUNC 0x004278c0 BEGIN
void CSpells::Render() {
    enum { IconCount = GameBonus::UnlimitedAmmo + 1, VisibleMask = (1 << IconCount) - 1 };
    if (!(spellMask & VisibleMask))
        return;

    IDSImage* target = static_cast<CDSApp*>(DAT_004b3b88)->GetBackBuffer();
    IDSImage* source = image;
    static ViewRect icons[IconCount] = {
        ViewRect(25, 0, 36, 14),
        ViewRect(0, 0, 11, 14),
        ViewRect(13, 0, 23, 14)
    };
    for (int i = 0; i < IconCount; ++i) {
        if (spellMask & (1u << i)) {
            const ViewRect& icon = icons[i];
            ViewRect destination = icon;
            destination.topLeft.x += screenBounds.left;
            destination.topLeft.y += screenBounds.top;
            destination.bottomRight.x += screenBounds.left;
            destination.bottomRight.y += screenBounds.top;
            target->BlitDispatch(destination.AsRect(), source, icon.AsRect(), NULL);
        }
    }
}
// !FUNC 0x004278c0 END

// !FUNC 0x00427b10 BEGIN
void* CSpells::CreateObject() {
    return new CSpells;
}
// !FUNC 0x00427b10 END

// !FUNC 0x00427d40 BEGIN
CSpells::CSpells(int x, int y, uchar playerIndex) : CDSBitmap(x, y, NULL) {
    enum { SpellIcons = 0x1004e };
    IDSStorage* resources = static_cast<CDSApp*>(DAT_004b3b88)->resources;
    CDSImage::RasterRef icons(resources->GetResource(SpellIcons, NULL));
    SetImage(icons);
    EnableEvents(CDSEventRecord::Notify);
    spellMask = 0;
    playerSlot = playerIndex;
}
// !FUNC 0x00427d40 END
