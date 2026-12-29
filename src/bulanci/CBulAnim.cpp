#include "CBulAnim.h"
#include "CGame.h"
#include "GameEvent.h"
#include "CDSClassRegistry.h"

extern ClassRegEntry dsAnimClass;

ClassRegEntry bulAnimClass(CBulAnim::ClassId, &dsAnimClass, CBulAnim::Create);

void CBulAnim::ApplyTeamPalette(uchar color) {
    uint palette[CDSRasterBlit::MaxPaletteEntries];
    CGame::ClearTeamPalette(palette);
    CGame::BuildPlayerPalette(palette, color);
    IDSBitmap::SetPalette(palette);
}

void CBulAnim::OnEvent(ushort message, uint first, uint second) {
    if (message == GameEvent::ColorSelected) {
        if (playerSlot == GameEvent::SelectedPlayer(first))
            ApplyTeamPalette(GameEvent::SelectedColor(first));
    } else {
        CDSView::OnEvent(message, first, second);
    }
}

ClassRegEntry* CBulAnim::GetObjectClassTable() {
    return &bulAnimClass;
}

void* __cdecl CBulAnim::Create() {
    return new CBulAnim;
}
