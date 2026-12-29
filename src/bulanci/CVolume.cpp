#include "CVolume.h"
#include "CDSClassRegistry.h"
#include "CDSAudioBank.h"

ClassRegEntry* CVolume::GetObjectClassTable() {
    return &volumeClass;
}

CVolume::CVolume(const ViewRect& bounds, const uint* resources)
    : CScrollBar(bounds, resources) {
    EnableOptions(Focusable);
}

void CVolume::StopAudioPreview() {
    if (preview) {
        preview->Stop(true);
        preview.Clear();
    }
}

void CVolume::OnMouseUp(const IDSImage::Point* point, ushort buttons) {
    StopAudioPreview();
    CScrollBar::OnMouseUp(point, buttons);
}

void* __cdecl CVolume::CreateObject() {
    return new CVolume;
}

CVolume::~CVolume() {
    StopAudioPreview();
}

void CVolume::OnMouseDown(const IDSImage::Point* point, ushort buttons) {
    AcquireKeyboardFocus();
    CScrollBar::OnMouseDown(point, buttons);
    preview.Reset(CDSAudioBank::TriggerBankSample(CDSAudioPlayer::EffectsChannel, 0,
                                                 CDSAudioBank::VolumePreviewSample, 0, 0, true));
    preview->AddRef();
    CDSAudioPlayer::PlayAndRelease(preview, mouseCapture == this);
}

ClassRegEntry volumeClass(CVolume::ClassId, &scrollBarClass, CVolume::CreateObject);
