#include "CBitmap.h"

// !FUNC 0x00416510 BEGIN
// Implicit destructor and interface adjustments.
// !FUNC 0x00416510 END

// !FUNC 0x00416590 BEGIN
void CGameView::CGameView_InitGamingFields() {
    state68 = 0;
    active = 0;
    state6A = 0;
    slot = 0xff;
    gaming = 0;
}
// !FUNC 0x00416590 END

// !FUNC 0x00419070 BEGIN
CBitmap::CBitmap() { SetOwner(this); }
// !FUNC 0x00419070 END


// !FUNC 0x00419120 BEGIN
char** CBitmap::GetObjectClassTable() {
    return reinterpret_cast<char**>(&DAT_004b3818);
}
// !FUNC 0x00419120 END


// !FUNC 0x00419140 BEGIN
// Implicit destructor and interface adjustments.
// !FUNC 0x00419140 END

// !FUNC 0x00419160 BEGIN
// Implicit destructor and interface adjustments.
// !FUNC 0x00419160 END

// !FUNC 0x00419170 BEGIN
// Implicit destructor and interface adjustments.
// !FUNC 0x00419170 END

// !FUNC 0x00419180 BEGIN
// Implicit destructor and interface adjustments.
// !FUNC 0x00419180 END

// !FUNC 0x00419190 BEGIN
// Implicit destructor and interface adjustments.
// !FUNC 0x00419190 END

// !FUNC 0x0041a780 BEGIN
CBitmap* CBitmap::CreateObject() {
    return new CBitmap;
}
// !FUNC 0x0041a780 END

// !FUNC 0x00419130 BEGIN
void CBitmap::Render() {
    DrawImage();
}
// !FUNC 0x00419130 END


// !FUNC 0x004191a0 BEGIN
CBitmap::CBitmap(CDSImage::Point position, CDSImage::Raster* source)
    : IDSBitmap(source) {
    bounds.SetOrigin(position);
    SetOwner(this);
}
// !FUNC 0x004191a0 END
