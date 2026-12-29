#include "CVolume.h"

// !PROLOGUE BEGIN
#include "CDSClassRegistry.h"
// !PROLOGUE END
#include "CDSAudioBank.h"


// !FUNC 0x0040be30 BEGIN
ClassRegEntry* CVolume::GetObjectClassTable() {
    return &DAT_004b36a4;
}
// !FUNC 0x0040be30 END

// !FUNC 0x0040be40 BEGIN
// Deleting destructor and interface adjustments.
// !FUNC 0x0040be40 END

// !FUNC 0x0040be50 BEGIN
// Deleting destructor and interface adjustments.
// !FUNC 0x0040be50 END

// !FUNC 0x0040be60 BEGIN
// Deleting destructor and interface adjustments.
// !FUNC 0x0040be60 END

// !FUNC 0x0040be70 BEGIN
// Deleting destructor and interface adjustments.
// !FUNC 0x0040be70 END

// !FUNC 0x0040e1b0 BEGIN
CVolume::CVolume(const ViewRect& bounds, const uint* resources)
    : CScrollBar(bounds, resources) {
    options |= 1;
}
// !FUNC 0x0040e1b0 END

// !FUNC 0x0040e230 BEGIN
/* 40E230-40E261 00031 */
void CVolume::StopAudioPreview() {
    if (preview.player) {
        preview.player->CDSAudioPlayer_Stop(1);
        preview.Release();
        preview.player = 0;
    }
}
// !FUNC 0x0040e230 END

// !FUNC 0x0040e270 BEGIN
/* 40E270-40E28D 0001D */
void CVolume::OnMouseUp(const int* point, ushort buttons) {
    StopAudioPreview();
    CScrollBar::OnMouseUp(point, buttons);
}
// !FUNC 0x0040e270 END

// !FUNC 0x0040f140 BEGIN
void* __cdecl CVolume::CreateObject() {
    return new CVolume;
}
// !FUNC 0x0040f140 END

// !FUNC 0x0040fa70 BEGIN
CVolume::~CVolume() {
    StopAudioPreview();
}
// !FUNC 0x0040fa70 END

// !FUNC 0x0040fb00 BEGIN
/* 40FB00-40FB6E 0006E */
void CVolume::OnMouseDown(const int* point, ushort buttons) {
    AcquireKeyboardFocus();
    CScrollBar::OnMouseDown(point, buttons);
    preview = CDSAudioBank::TriggerBankSample(1, 0, 30, 0, 0, true);
    preview.player->AddRef();
    CDSAudioPlayer::PlayAndRelease(preview.player, DAT_004b3b94 == this);
}
// !FUNC 0x0040fb00 END

// !FUNC 0x0040fc00 BEGIN
// Deleting destructor and interface adjustments.
// !FUNC 0x0040fc00 END

// !FUNC 0x0047b980 BEGIN
ClassRegEntry DAT_004b36a4(0x80b, &DAT_004b3314, CVolume::CreateObject);
// !FUNC 0x0047b980 END

// !FUNC 0x0047e170 BEGIN
// Compiler-generated cleanup for DAT_004b36a4.
// !FUNC 0x0047e170 END
