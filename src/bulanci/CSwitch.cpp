#include "CSwitch.h"
#include "CDSApp.h"
#include "CDSFlxFile.h"
#include "CDSAudioBank.h"
#include "CDSAudioPlayer.h"
#include "CDSClassRegistry.h"
#include "GameEvent.h"

ClassRegEntry switchClass(CSwitch::ClassId, &dsBitmapClass, CSwitch::CreateObject);

CSwitch::~CSwitch() {
    SetImage(0);
}

ClassRegEntry* CSwitch::GetObjectClassTable() {
    return &switchClass;
}

void CSwitch::OnMouseDown(const int*, ushort buttons) {
    if (buttons == MK_LBUTTON)
        ClaimModalFocusOnPress();
}

void CSwitch::CSwitch_PlayIdleTrack() {
    if (player.IsSuspended()) {
        player.SetCurrentTrack(IdleTrack, true);
        player.TM_Play(false);
    }
}

void CSwitch::PlayHoverTrack() {
    if (player.IsSuspended()) {
        player.SetCurrentTrack(HoverTrack, true);
        player.TM_Play(false);
        CDSAudioPlayer::PlayAndRelease(CDSAudioBank::TriggerBankSample(
            CDSAudioPlayer::EffectsChannel, 0, CDSAudioBank::SwitchSample, 0, 0, true), false);
    }
}

CSwitch::CSwitch() {}

void CSwitch::OnMouseEnter(const int*) {
    if (!selected)
        PlayHoverTrack();
}

void CSwitch::OnMouseLeave(const int*) {
    if (!selected)
        CSwitch_PlayIdleTrack();
}

void CSwitch::Click() {
    if (selected || (viewFlags & (Visible | Disabled)) != Visible)
        return;
    if ((player.CurrentFrame() == 1 && player.CurrentTrack() == HoverTrack) ||
        player.CurrentTrack() == IdleTrack)
        PlayHoverTrack();
    selected = true;
    SendEventIfPresent(parent, CDSEventRecord::Broadcast, GameEvent::SwitchPressed,
                       reinterpret_cast<uint>(this), 0);
    SendEventIfPresent(parent, CDSEventRecord::Command, command, 0, 0);
}

void CSwitch::OnEvent(ushort message, uint first, uint second) {
    CDSView::OnEvent(message, first, second);
    CSwitch* sender = reinterpret_cast<CSwitch*>(first);
    if (message == GameEvent::SwitchPressed && sender != this && sender->group == group && selected) {
        selected = false;
        CSwitch_PlayIdleTrack();
    }
}

void CSwitch::OnFrameTime(CDSImage::Raster*, ushort time) {
    if (time == ODSImage::EndOfTrack) {
        CDSApp* app = dsApp;
        if (player.CurrentTrack() == HoverTrack) {
            if (!HitTest(app->GetMousePosition()) && !selected)
                CSwitch_PlayIdleTrack();
        } else if (HitTest(app->GetMousePosition()) || selected) {
            PlayHoverTrack();
        }
    }
}

void* __cdecl CSwitch::CreateObject() {
    return new CSwitch;
}

void CSwitch::OnMouseUp(const int*, ushort buttons) {
    if (buttons & MK_LBUTTON) {
        CDSView_OnMouseUpModalInputRefresh();
        const int* cursor = dsApp->GetMousePosition();
        if (HitTest(cursor))
            Click();
    }
}

CSwitch::CSwitch(int x, int y, uchar groupId, ushort commandId) {
    bounds.SetOrigin(x, y);
    const uint tracks[TrackCount] = {HoverAnimation, IdleAnimation};
    for (int i = 0; i < TrackCount; ++i) {
        IDSStorage* resources = dsApp->resources;
        CDSStreamReference<CDSFlxFile> animation(
            static_cast<CDSFlxFile*>(resources->GetResource(tracks[i], 0)));
        animation->CloseStream();
        player.AddTrackSource(animation);
    }
    player.SetCurrentTrack(HoverTrack, true);
    SetImage(player.GetFrame());
    EnableEvents(CDSEventRecord::MouseMove | CDSEventRecord::MouseDown |
                 CDSEventRecord::MouseUp | CDSEventRecord::Notify);
    selected = false;
    command = commandId;
    group = groupId;
}
