#include "CVolume.h"

// !PROLOGUE BEGIN
#include "CDSClassRegistry.h"
// !PROLOGUE END
#include "CDSAudioBank.h"

// !FUNC 0x0040be30 BEGIN
ClassRegEntry* CVolume::GetObjectClassTable() {
    return &volumeClass;
}
// !FUNC 0x0040be30 END

// !FUNC 0x0040be40 BEGIN
// !FUNC 0x0040be40 END

// !FUNC 0x0040be50 BEGIN
// !FUNC 0x0040be50 END

// !FUNC 0x0040be60 BEGIN
// !FUNC 0x0040be60 END

// !FUNC 0x0040be70 BEGIN
// !FUNC 0x0040be70 END

// !FUNC 0x0040e1b0 BEGIN
CVolume::CVolume(const ViewRect& bounds, const uint* resources)
    : CScrollBar(bounds, resources) {
    EnableOptions(Focusable);
}
// !FUNC 0x0040e1b0 END

// !FUNC 0x0040e230 BEGIN
void CVolume::StopAudioPreview() {
    if (preview) {
        preview->CDSAudioPlayer_Stop(true);
        preview.Clear();
    }
}
// !FUNC 0x0040e230 END

// !FUNC 0x0040e270 BEGIN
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
void CVolume::OnMouseDown(const int* point, ushort buttons) {
    AcquireKeyboardFocus();
    CScrollBar::OnMouseDown(point, buttons);
    preview.Reset(CDSAudioBank::TriggerBankSample(CDSAudioPlayer::EffectsChannel, 0,
                                                 CDSAudioBank::VolumePreviewSample, 0, 0, true));
    preview->AddRef();
    CDSAudioPlayer::PlayAndRelease(preview, mouseCapture == this);
}
// !FUNC 0x0040fb00 END

// !FUNC 0x0040fc00 BEGIN
// !FUNC 0x0040fc00 END

// !FUNC 0x0047b980 BEGIN
ClassRegEntry volumeClass(CVolume::ClassId, &scrollBarClass, CVolume::CreateObject);
// !FUNC 0x0047b980 END

// !FUNC 0x0047e170 BEGIN
// !FUNC 0x0047e170 END
