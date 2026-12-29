#include "CSpells.h"
#include "GameResource.h"
#include "CDSClassRegistry.h"
#include "CDSApp.h"
#include "ViewRect.h"
#include "GameEvent.h"

ClassRegEntry spellsClass(CSpells::ClassId, &dsBitmapClass, CSpells::CreateObject);

void CSpells::OnEvent(ushort message, uint value, uint extra) {
    switch (message) {
    case GameEvent::StartBonus:
        if (GameEvent::BonusPlayer(value) == playerSlot) {
            spellMask |= 1u << GameEvent::BonusKind(value);
            Invalidate(NULL, false);
        }
        break;
    case GameEvent::EndBonus:
        if (GameEvent::BonusPlayer(value) == playerSlot) {
            spellMask &= ~(1u << GameEvent::BonusKind(value));
            Invalidate(NULL, false);
        }
        break;
    default:
        CDSView::OnEvent(message, value, extra);
    }
}

ClassRegEntry* CSpells::GetObjectClassTable() {
    return &spellsClass;
}

void CSpells::Render() {
    enum { IconCount = GameBonus::UnlimitedAmmo + 1, VisibleMask = (1 << IconCount) - 1 };
    if (!(spellMask & VisibleMask))
        return;

    IDSImage* target = dsApp->GetBackBuffer();
    IDSImage* source = GetImage();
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

void* CSpells::CreateObject() {
    return new CSpells;
}

CSpells::CSpells(int x, int y, uchar playerIndex) : CDSBitmap(x, y, NULL) {
    IDSStorage* resources = dsApp->resources;
    CDSImage::RasterRef icons(resources->GetResource(GameResource::SpellIcons, NULL));
    SetImage(icons);
    EnableEvents(CDSEventRecord::Notify);
    spellMask = 0;
    playerSlot = playerIndex;
}
