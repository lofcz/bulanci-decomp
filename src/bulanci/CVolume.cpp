#include "CVolume.h"
#include "CDSClassRegistry.h"
#include "GameSound.h"
#include "GameSample.h"

CVolume::CVolume(const ViewRect& bounds, const uint* resources) : CScrollBar(bounds, resources) {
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

CVolume::~CVolume() {
    StopAudioPreview();
}

void CVolume::OnMouseDown(const IDSImage::Point* point, ushort buttons) {
    AcquireKeyboardFocus();
    CScrollBar::OnMouseDown(point, buttons);
    preview.Reset(GameSound::CreateCue(GameSample::VolumePreview));
    preview->AddRef();
    GameSound::PlayAndRelease(preview, mouseCapture == this);
}

DS_IMPLEMENT_CLASS(CVolume, CScrollBar);
