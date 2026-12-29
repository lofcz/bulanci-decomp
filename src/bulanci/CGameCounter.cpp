#include "CGameCounter.h"
#include "GameEvent.h"
#include "CDSClassRegistry.h"
#include "CDSAudioBank.h"
#include "CDSAudioPlayer.h"
#include "CDSApp.h"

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

CGameCounter::CGameCounter() {}

ClassRegEntry* CGameCounter::GetObjectClassTable() {
    return &gameCounterClass;
}

void* __cdecl CGameCounter::CreateObject() {
    return new CGameCounter;
}

CGameCounter::CGameCounter(CDSImage::Raster* background) {
    IDSStorage* catalog = dsApp->resources;
    enum { UnlitLight = 0x10022, ReadyLight = 0x10023, StartSignal = 0x10024 };
    CDSImage::RasterRef unlit(catalog->GetResource(UnlitLight, 0));
    lightImages[Ready].AssignResource(catalog->GetResource(ReadyLight, 0));
    lightImages[Start].AssignResource(catalog->GetResource(StartSignal, 0));
    CDSView_AddChild(new CDSBitmap(0, 0, background), 0);
    enum { FirstLightX = 517, LightY = 537, LightSpacing = 70 };
    int x = FirstLightX;
    for (int i = 0; i < LightCount; x += LightSpacing, ++i) {
        lights[i] = new CDSBitmap(x, LightY, unlit);
        CDSView_AddChild(lights[i], 0);
    }
    bounds.SetOrigin(0, 0);
    bounds.SetSize(IDSImage::Point(background->dimensions.x, background->dimensions.y));
    EnableEvents(CDSEventRecord::MouseEvents | CDSEventRecord::Command | CDSEventRecord::Notify);
}

ClassRegEntry gameCounterClass(CGameCounter::ClassId, &viewClass, CGameCounter::CreateObject);
