#include "CSwitch.h"
#include "CDSApp.h"
#include "CDSFlxFile.h"
#include "CDSAudioBank.h"
#include "CDSAudioPlayer.h"
#include "CDSClassRegistry.h"

namespace {
    struct AnimationRef {
        CDSFlxFile* value;
        ~AnimationRef() { value->ReleaseObject(); }
    };
}

// !FUNC 0x0047c140 BEGIN
ClassRegEntry switchClass(0x7d3, reinterpret_cast<ClassRegEntry*>(&DAT_004b830c), CSwitch::CreateObject);
// !FUNC 0x0047c140 END

// !FUNC 0x0047e420 BEGIN
// VC8 generates the cleanup for switchClass.
// !FUNC 0x0047e420 END

// !FUNC 0x00423950 BEGIN
CSwitch::~CSwitch() {
    SetImage(0);
}
// !FUNC 0x00423950 END

// !FUNC 0x004239e0 BEGIN
/* 4239E0-4239E6 00006 */
char** CSwitch::GetObjectClassTable() {
    return reinterpret_cast<char**>(&switchClass);
}
// !FUNC 0x004239e0 END

// !FUNC 0x004239f0 BEGIN
/* 4239F0-423A00 00010 */
void CSwitch::OnMouseDown(const int*, ushort buttons) {
    if (buttons == 1)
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
/* 423EF0-423F1F 0002F */
void CSwitch::CSwitch_PlayIdleTrack() {
    if (player.Scheduler_GetEventSlot(0)->flags & IDSUpdated::EventSlot::Suspended) {
        player.SetCurrentTrack(1, 1);
        player.TM_Play(0);
    }
}
// !FUNC 0x00423ef0 END

// !FUNC 0x00423f20 BEGIN
/* 423F20-423F6E 0004E */
void CSwitch::PlayHoverTrack() {
    if (player.Scheduler_GetEventSlot(0)->flags & IDSUpdated::EventSlot::Suspended) {
        player.SetCurrentTrack(0, 1);
        player.TM_Play(0);
        CDSAudioPlayer::PlayAndRelease(
            CDSAudioBank::TriggerBankSample(1, 0, 0, 0, 0, true), false);
    }
}
// !FUNC 0x00423f20 END

// !FUNC 0x004244a0 BEGIN
CSwitch::CSwitch() {}
// !FUNC 0x004244a0 END

// !FUNC 0x00424cf0 BEGIN
/* 424CF0-424D01 00011 */
void CSwitch::OnMouseEnter(const int*) {
    if (!pressed)
        PlayHoverTrack();
}
// !FUNC 0x00424cf0 END

// !FUNC 0x00424d10 BEGIN
/* 424D10-424D21 00011 */
void CSwitch::OnMouseLeave(const int*) {
    if (!pressed)
        CSwitch_PlayIdleTrack();
}
// !FUNC 0x00424d10 END

// !FUNC 0x00424d30 BEGIN
void CSwitch::Click() {
    if (pressed || (viewFlags & (Visible | Disabled)) != Visible)
        return;
    if ((player.CurrentFrame() == 1 && player.CurrentTrack() == 0) || player.CurrentTrack() == 1)
        PlayHoverTrack();
    pressed = 1;
    SendEventIfPresent(parent, 0x400, 0xc8, reinterpret_cast<uint>(this), 0);
    SendEventIfPresent(parent, 0x100, command, 0, 0);
}
// !FUNC 0x00424d30 END

// !FUNC 0x00424dc0 BEGIN
/* 424DC0-424E09 00049 */
void CSwitch::OnEvent(ushort message, uint first, uint second) {
    CDSView::OnEvent(message, first, second);
    CSwitch* sender = reinterpret_cast<CSwitch*>(first);
    if (message == 0xc8 && sender != this && sender->group == group && pressed) {
        pressed = 0;
        CSwitch_PlayIdleTrack();
    }
}
// !FUNC 0x00424dc0 END

// !FUNC 0x00424e10 BEGIN
void CSwitch::OnFrameTime(CDSImage::Raster*, uint time) {
    if (ushort(time) == 0xffff) {
        CDSApp* app = static_cast<CDSApp*>(DAT_004b3b88);
        if (player.CurrentTrack() == 0) {
            if (!HitTest(app->mousePosition) && !pressed)
                CSwitch_PlayIdleTrack();
        } else if (HitTest(app->mousePosition) || pressed) {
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
    if (buttons & 1) {
        CDSView_OnMouseUpModalInputRefresh();
        const int* cursor = static_cast<CDSApp*>(DAT_004b3b88)->mousePosition;
        if (HitTest(cursor))
            Click();
    }
}
// !FUNC 0x00425260 END

// !FUNC 0x00424bc0 BEGIN
/* 424BC0-424CED 0012D */
CSwitch::CSwitch(int x, int y, uchar groupId, ushort commandId) {
    bounds.left = x;
    bounds.top = y;
    uint tracks[] = {0x100d4, 0x100d5};
    for (int i = 0; i < 2; ++i) {
        AnimationRef animation = {reinterpret_cast<CDSFlxFile*>(
            static_cast<CDSApp*>(DAT_004b3b88)->resources->GetResource(tracks[i], 0))};
        animation.value->CloseStream();
        player.AddTrackSource(static_cast<IDSVideoSource*>(animation.value));
    }
    player.SetCurrentTrack(0, 1);
    SetImage(player.GetFrame());
    EnableEvents(0x238);
    pressed = 0;
    command = commandId;
    group = groupId;
}
// !FUNC 0x00424bc0 END

