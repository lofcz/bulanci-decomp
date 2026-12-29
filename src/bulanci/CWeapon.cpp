#include "CWeapon.h"

// !PROLOGUE BEGIN
#include "CBulanek.h"
#include "_Globals.h"

static inline void SetRaster(CDSImage::RasterRef& current, CDSImage::Raster* next) {
    if (next)
        _Globals::CDSObject_AddRef(next);
    if (current.image)
        current->Release();
    current.image = next;
}
// !PROLOGUE END

// !FUNC 0x00416750 BEGIN
/* 416750-41676C 0001C */
// src: RTTI CWeapon, vtable 481EF4.
void CWeapon::ReleaseObject() {
    player.TM_PauseAndStampClock();
    delete this;
}
// !FUNC 0x00416750 END

// !FUNC 0x004179a0 BEGIN
/* 4179A0-4179BC 0001C */
// src: reasoned from the firing and empty-weapon sounds in 41FCE0.
void CWeapon::PlaySound(int sound) {
    _Globals::TriggerSoundEffect(sound, kind, &owner->bounds);
}
// !FUNC 0x004179a0 END

// !FUNC 0x004179e0 BEGIN
/* 4179E0-4179F8 00018 */
// src: reasoned from the paired actor and weapon direction change at 419802.
void CWeapon::SetFacing(uchar direction) {
    if (player.CurrentTrack() != direction)
        player.SetCurrentTrack(direction, 1);
}
// !FUNC 0x004179e0 END

// !FUNC 0x00417a00 BEGIN
/* 417A00-417A13 00013 */
// src: RTTI ODSImage, slot at 481EE0 receives regions from 436EB0.
void CWeapon::OnRegions(CDSImage::Raster*, int, const CDSImage::Region* regions) {
    origin = regions->position;
}
// !FUNC 0x00417a00 END

// !FUNC 0x00418f60 BEGIN
/* 418F60-418F66 00006 */
// src: RTTI CWeapon, vtable 481EEC.
char** CWeapon::GetObjectClassTable() {
    return reinterpret_cast<char**>(&DAT_004b3754);
}
// !FUNC 0x00418f60 END

// !FUNC 0x0041bf70 BEGIN
/* 41BF70-41BF7F 0000F */
// src: RTTI ODSImage, slot at 481ED4 receives dirty areas from 436E40.
void CWeapon::OnDirty(CDSImage::Raster*, const RECT*, uint) {
    if (owner)
        owner->CBulanek_SyncWeaponWalkFromTrack();
}
// !FUNC 0x0041bf70 END

// !FUNC 0x0041c550 BEGIN
/* 41C550-41C5F1 000A1 */
void CWeapon::CWeapon_dtor() { STUB_BODY(); }
// !FUNC 0x0041c550 END

// !FUNC 0x0041c600 BEGIN
/* 41C600-41C610 00010 */
// src: RTTI ODSImage, slot at 481EDC replaces the observed image.
void CWeapon::OnTrackSwitch(CDSImage::Raster*, void* track) {
    SetImage(static_cast<CDSImage::Raster*>(track));
}
// !FUNC 0x0041c600 END

// !FUNC 0x0041dae0 BEGIN
/* 41DAE0-41DAFE 0001E */
void* CWeapon::CWeapon_ScalarDeletingDtor(uchar flags) { STUB_BODY(); return 0; }
// !FUNC 0x0041dae0 END

// !FUNC 0x004212b0 BEGIN
/* 4212B0-4215AD 002FD */
void CWeapon::OnFrameTime(CDSImage::Raster* image, uint time) { STUB_BODY(); }
// !FUNC 0x004212b0 END

// !FUNC 0x0041bf80 BEGIN
/* 41BF80-41C003 00083 */
// src: reasoned from 41DD42 and the ODSImage subscription at 41BFF8.
void CWeapon::SetImage(CDSImage::Raster* newImage) {
    if (currentImage.image) {
        currentImage->Unsubscribe(this);
        SetRaster(currentImage, NULL);
    }
    if (newImage) {
        SetRaster(currentImage, newImage);
        currentImage->Subscribe(this);
    }
}
// !FUNC 0x0041bf80 END

// !FUNC 0x0041dbc0 BEGIN
/* 41DBC0-41DD6D 001AD */
void CWeapon::CWeapon_ctor(CBulanek* owner, uchar kind, uchar direction) { STUB_BODY(); }
// !FUNC 0x0041dbc0 END

// !FUNC 0x0041fce0 BEGIN
/* 41FCE0-41FDE4 00104 */
void CWeapon::CWeapon_FirePistol() { STUB_BODY(); }
// !FUNC 0x0041fce0 END

