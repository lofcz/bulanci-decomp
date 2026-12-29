#include "CBulAnim.h"
#include "CGame.h"
#include "GameEvent.h"
#include "CDSClassRegistry.h"

ClassRegEntry CBulAnim::classInfo(ClassId, &CDSAnim::classInfo, CreateObject);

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
    return &classInfo;
}

void* __cdecl CBulAnim::CreateObject() {
    return new CBulAnim;
}
