#include "CBulAnim.h"
#include "CGame.h"
#include "GameEvent.h"
#include "CDSClassRegistry.h"

extern ClassRegEntry dsAnimClass;

ClassRegEntry bulAnimClass(CBulAnim::ClassId, &dsAnimClass, CBulAnim::Create);

void CBulAnim::ApplyTeamPalette(uchar color) {
    uint palette[CDSRasterBlit::MaxPaletteEntries];
    for (int i = 0; i < CDSRasterBlit::MaxPaletteEntries; ++i)
        palette[i] = 0xffffffff;
    CGame::BuildTeamPaletteLut(palette, color);
    IDSBitmap::SetPalette(palette);
}

void CBulAnim::OnEvent(ushort message, uint first, uint second) {
    if (message == GameEvent::ColorSelected) {
        if (team == static_cast<uchar>(first))
            ApplyTeamPalette(static_cast<uchar>(first >> 8));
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
