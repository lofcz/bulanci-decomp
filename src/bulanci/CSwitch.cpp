#include "CSwitch.h"
#include "CDSApp.h"
#include "CDSFlxFile.h"
#include "CDSAudioBank.h"
#include "CDSAudioPlayer.h"
#include "CDSClassRegistry.h"
#include "GameEvent.h"

// !FUNC 0x0047c140 BEGIN
ClassRegEntry switchClass(CSwitch::ClassId, &DAT_004b830c, CSwitch::CreateObject);
// !FUNC 0x0047c140 END

// !FUNC 0x0047e420 BEGIN
// !FUNC 0x0047e420 END

// !FUNC 0x00423950 BEGIN
CSwitch::~CSwitch() {
    SetImage(0);
}
// !FUNC 0x00423950 END

// !FUNC 0x004239e0 BEGIN
ClassRegEntry* CSwitch::GetObjectClassTable() {
    return &switchClass;
}
// !FUNC 0x004239e0 END

// !FUNC 0x004239f0 BEGIN
void CSwitch::OnMouseDown(const int*, ushort buttons) {
    if (buttons == MK_LBUTTON)
        ClaimModalFocusOnPress();
}
// !FUNC 0x004239f0 END

// !FUNC 0x00423ad0 BEGIN
// !FUNC 0x00423ad0 END

// !FUNC 0x00423ae0 BEGIN
// !FUNC 0x00423ae0 END

// !FUNC 0x00423af0 BEGIN
// !FUNC 0x00423af0 END

// !FUNC 0x00423b00 BEGIN
// !FUNC 0x00423b00 END

// !FUNC 0x00423b30 BEGIN
// !FUNC 0x00423b30 END

// !FUNC 0x00423ef0 BEGIN
void CSwitch::CSwitch_PlayIdleTrack() {
    if (player.IsSuspended()) {
        player.SetCurrentTrack(IdleTrack, true);
        player.TM_Play(false);
    }
}
// !FUNC 0x00423ef0 END

// !FUNC 0x00423f20 BEGIN
void CSwitch::PlayHoverTrack() {
    if (player.IsSuspended()) {
        player.SetCurrentTrack(HoverTrack, true);
        player.TM_Play(false);
        CDSAudioPlayer::PlayAndRelease(CDSAudioBank::TriggerBankSample(
            CDSAudioPlayer::EffectsChannel, 0, CDSAudioBank::SwitchSample, 0, 0, true), false);
    }
}
// !FUNC 0x00423f20 END

// !FUNC 0x004244a0 BEGIN
CSwitch::CSwitch() {}
// !FUNC 0x004244a0 END

// !FUNC 0x00424cf0 BEGIN
void CSwitch::OnMouseEnter(const int*) {
    if (!selected)
        PlayHoverTrack();
}
// !FUNC 0x00424cf0 END

// !FUNC 0x00424d10 BEGIN
void CSwitch::OnMouseLeave(const int*) {
    if (!selected)
        CSwitch_PlayIdleTrack();
}
// !FUNC 0x00424d10 END

// !FUNC 0x00424d30 BEGIN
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
// !FUNC 0x00424d30 END

// !FUNC 0x00424dc0 BEGIN
void CSwitch::OnEvent(ushort message, uint first, uint second) {
    CDSView::OnEvent(message, first, second);
    CSwitch* sender = reinterpret_cast<CSwitch*>(first);
    if (message == GameEvent::SwitchPressed && sender != this && sender->group == group && selected) {
        selected = false;
        CSwitch_PlayIdleTrack();
    }
}
// !FUNC 0x00424dc0 END

// !FUNC 0x00424e10 BEGIN
void CSwitch::OnFrameTime(CDSImage::Raster*, ushort time) {
    if (time == ODSImage::EndOfTrack) {
        CDSApp* app = static_cast<CDSApp*>(DAT_004b3b88);
        if (player.CurrentTrack() == HoverTrack) {
            if (!HitTest(app->mousePosition) && !selected)
                CSwitch_PlayIdleTrack();
        } else if (HitTest(app->mousePosition) || selected) {
            PlayHoverTrack();
        }
    }
}
// !FUNC 0x00424e10 END

// !FUNC 0x00425160 BEGIN
void* __cdecl CSwitch::CreateObject() {
    return new CSwitch;
}
// !FUNC 0x00425160 END

// !FUNC 0x00425260 BEGIN
void CSwitch::OnMouseUp(const int*, ushort buttons) {
    if (buttons & MK_LBUTTON) {
        CDSView_OnMouseUpModalInputRefresh();
        const int* cursor = static_cast<CDSApp*>(DAT_004b3b88)->mousePosition;
        if (HitTest(cursor))
            Click();
    }
}
// !FUNC 0x00425260 END

// !FUNC 0x00424bc0 BEGIN
CSwitch::CSwitch(int x, int y, uchar groupId, ushort commandId) {
    bounds.SetOrigin(x, y);
    const uint tracks[TrackCount] = {HoverAnimation, IdleAnimation};
    for (int i = 0; i < TrackCount; ++i) {
        IDSStorage* resources = static_cast<CDSApp*>(DAT_004b3b88)->resources;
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
// !FUNC 0x00424bc0 END

