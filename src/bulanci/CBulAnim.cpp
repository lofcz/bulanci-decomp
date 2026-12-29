#include "CBulAnim.h"
#include "CGame.h"
#include "GameEvent.h"
#include "CDSClassRegistry.h"

extern ClassRegEntry dsAnimClass;

// !FUNC 0x0047b710 BEGIN
ClassRegEntry bulAnimClass(CBulAnim::ClassId, &dsAnimClass, CBulAnim::Create);
// !FUNC 0x0047b710 END

// !FUNC 0x0047e0a0 BEGIN
// !FUNC 0x0047e0a0 END

// !FUNC 0x0040afd0 BEGIN
void CBulAnim::ApplyTeamPalette(uchar color) {
    uint palette[CDSRasterBlit::MaxPaletteEntries];
    for (int i = 0; i < CDSRasterBlit::MaxPaletteEntries; ++i)
        palette[i] = 0xffffffff;
    CGame::BuildTeamPaletteLut(palette, color);
    IDSBitmap::SetPalette(palette);
}
// !FUNC 0x0040afd0 END

// !FUNC 0x0040b020 BEGIN
void CBulAnim::OnEvent(ushort message, uint first, uint second) {
    if (message == GameEvent::ColorSelected) {
        if (team == static_cast<uchar>(first))
            ApplyTeamPalette(static_cast<uchar>(first >> 8));
    } else {
        CDSView::OnEvent(message, first, second);
    }
}
// !FUNC 0x0040b020 END

// !FUNC 0x0040b870 BEGIN
ClassRegEntry* CBulAnim::GetObjectClassTable() {
    return &bulAnimClass;
}
// !FUNC 0x0040b870 END

// !FUNC 0x0040eaa0 BEGIN
void* __cdecl CBulAnim::Create() {
    return new CBulAnim;
}
// !FUNC 0x0040eaa0 END
