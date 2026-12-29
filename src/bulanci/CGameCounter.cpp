#include "CGameCounter.h"
#include "GameEvent.h"
#include "CDSClassRegistry.h"
#include "CDSAudioBank.h"
#include "CDSAudioPlayer.h"
#include "CDSApp.h"

// !FUNC 0x0040b140 BEGIN

void CGameCounter::OnEvent(ushort message, uint index, uint data) {
    if (message == GameEvent::Countdown) {
        if (index == LightCount) {
            PostEvent(CDSEventRecord::Command, CDSEventRecord::Accept, 0, 0);
            return;
        }
        if (index < StartLight) {
            lights[index]->SetImage(lightImages[Ready]);
            CDSAudioPlayer::PlayAndRelease(CDSAudioBank::TriggerBankSample(
                CDSAudioPlayer::EffectsChannel, 0, CDSAudioBank::CountdownSample, 0, 0, true), false);
        } else {
            lights[StartLight]->SetImage(lightImages[Start]);
            CDSAudioPlayer::PlayAndRelease(CDSAudioBank::TriggerBankSample(
                CDSAudioPlayer::EffectsChannel, 0, CDSAudioBank::StartStopSample, 0, 0, true), false);
        }
        lights[index]->Invalidate(0, false);
    } else {
        CDSView::OnEvent(message, index, data);
    }
}
// !FUNC 0x0040b140 END

// !FUNC 0x0040bc20 BEGIN

CGameCounter::CGameCounter() {}
// !FUNC 0x0040bc20 END

// !FUNC 0x0040bca0 BEGIN

ClassRegEntry* CGameCounter::GetObjectClassTable() {
    return &DAT_004b35f0;
}
// !FUNC 0x0040bca0 END

// !FUNC 0x0040bcb0 BEGIN

// !FUNC 0x0040bcb0 END

// !FUNC 0x0040bcc0 BEGIN

// !FUNC 0x0040bcc0 END

// !FUNC 0x0040bcd0 BEGIN

// !FUNC 0x0040bcd0 END

// !FUNC 0x0040ef40 BEGIN

// !FUNC 0x0040ef40 END

// !FUNC 0x0040eed0 BEGIN
void* __cdecl CGameCounter::CreateObject() {
    return new CGameCounter;
}
// !FUNC 0x0040eed0 END

// !FUNC 0x0040bce0 BEGIN
// !FUNC 0x0040bce0 END

// !FUNC 0x00410e20 BEGIN
CGameCounter::CGameCounter(CDSImage::Raster* background) {
    IDSStorage* catalog = static_cast<CDSApp*>(DAT_004b3b88)->resources;
    enum { UnlitLight = 0x10022, ReadyLight = 0x10023, StartSignal = 0x10024 };
    CDSImage::RasterRef unlit(catalog->GetResource(UnlitLight, 0));
    lightImages[Ready].AssignResource(catalog->GetResource(ReadyLight, 0));
    lightImages[Start].AssignResource(catalog->GetResource(StartSignal, 0));
    CDSView_AddChild(new CDSBitmap(0, 0, background), 0);
    int x = 517;
    for (int i = 0; i < LightCount; x += 70, ++i) {
        lights[i] = new CDSBitmap(x, 537, unlit);
        CDSView_AddChild(lights[i], 0);
    }
    bounds.SetOrigin(IDSImage::Point(0, 0));
    bounds.SetSize(IDSImage::Point(background->dimensions.x, background->dimensions.y));
    EnableEvents(CDSEventRecord::MouseEvents | CDSEventRecord::Command | CDSEventRecord::Notify);
}
// !FUNC 0x00410e20 END

// !FUNC 0x0047b7d0 BEGIN
ClassRegEntry DAT_004b35f0(CGameCounter::ClassId, &DAT_004b3bac, CGameCounter::CreateObject);
// !FUNC 0x0047b7d0 END

// !FUNC 0x0047e0e0 BEGIN
// !FUNC 0x0047e0e0 END
