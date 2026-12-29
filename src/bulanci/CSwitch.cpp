#include "CSwitch.h"
#include "CDSApp.h"
#include "CDSFlxFile.h"
#include "CDSAudioBank.h"
#include "CDSAudioPlayer.h"
#include "CDSClassRegistry.h"
#include "GameEvent.h"
#include "GameResource.h"

ClassRegEntry switchClass(CSwitch::ClassId, &dsBitmapClass, CSwitch::CreateObject);

CSwitch::~CSwitch() {
    SetImage(0);
}

ClassRegEntry* CSwitch::GetObjectClassTable() {
    return &switchClass;
}

void CSwitch::OnMouseDown(const IDSImage::Point*, ushort buttons) {
    if (buttons == MK_LBUTTON)
        CaptureMouse();
}

void CSwitch::PlayIdleTrack() {
    if (player.IsSuspended()) {
        player.SetCurrentTrack(IdleTrack, true);
        player.Play(false);
    }
}

void CSwitch::PlayHoverTrack() {
    if (player.IsSuspended()) {
        player.SetCurrentTrack(HoverTrack, true);
        player.Play(false);
        CDSAudioPlayer::PlayAndRelease(CDSAudioBank::TriggerBankSample(
            CDSAudioPlayer::EffectsChannel, 0, CDSAudioBank::SwitchSample, 0, 0, true), false);
    }
}

CSwitch::CSwitch() {}

void CSwitch::OnMouseEnter(const IDSImage::Point*) {
    if (!selected)
        PlayHoverTrack();
}

void CSwitch::OnMouseLeave(const IDSImage::Point*) {
    if (!selected)
        PlayIdleTrack();
}

void CSwitch::Click() {
    if (selected || (viewFlags & (Visible | Disabled)) != Visible)
        return;
    if ((player.CurrentFrame() == 1 && player.CurrentTrack() == HoverTrack) ||
        player.CurrentTrack() == IdleTrack)
        PlayHoverTrack();
    selected = true;
    SendControlEvent(CDSEventRecord::Broadcast, GameEvent::SwitchPressed);
    SendEventIfPresent(parent, CDSEventRecord::Command, command, 0, 0);
}

void CSwitch::OnEvent(ushort message, uint first, uint second) {
    CDSView::OnEvent(message, first, second);
    CSwitch* sender = static_cast<CSwitch*>(EventSender(first));
    if (message == GameEvent::SwitchPressed && sender != this && sender->group == group && selected) {
        selected = false;
        PlayIdleTrack();
    }
}

void CSwitch::OnFrameTime(CDSImage::Raster*, ushort time) {
    if (time == ODSImage::EndOfTrack) {
        CDSApp* app = dsApp;
        if (player.CurrentTrack() == HoverTrack) {
            if (!HitTest(app->GetMousePosition()) && !selected)
                PlayIdleTrack();
        } else if (HitTest(app->GetMousePosition()) || selected) {
            PlayHoverTrack();
        }
    }
}

void* __cdecl CSwitch::CreateObject() {
    return new CSwitch;
}

void CSwitch::OnMouseUp(const IDSImage::Point*, ushort buttons) {
    if (buttons & MK_LBUTTON) {
        ReleaseMouseCapture();
        const IDSImage::Point* cursor = dsApp->GetMousePosition();
        if (HitTest(cursor))
            Click();
    }
}

CSwitch::CSwitch(int x, int y, uchar groupId, ushort commandId) {
    bounds.SetOrigin(x, y);
    const uint tracks[TrackCount] = {GameResource::SwitchHover, GameResource::SwitchIdle};
    for (int i = 0; i < TrackCount; ++i) {
        IDSStorage* resources = dsApp->resources;
        CDSReference<CDSFlxFile> animation(resources->GetResourceAs<CDSFlxFile>(tracks[i]));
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
