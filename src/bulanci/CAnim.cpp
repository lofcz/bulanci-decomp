#include "CAnim.h"
#include "CDSClassRegistry.h"
#include "CGameView.h"

// !FUNC 0x0047bba0 BEGIN
ClassRegEntry DAT_004b3768(CAnim::ClassId, &DAT_004b3818, CAnim::CreateObject);
// !FUNC 0x0047bba0 END

// !FUNC 0x0047e220 BEGIN
// !FUNC 0x0047e220 END

// !FUNC 0x0047bbd0 BEGIN
CDSInterfaceLink animInterface(&DAT_004b3768, &DAT_004b8304,
    CastClassInterface<CAnim, IDSAnim>);
// !FUNC 0x0047bbd0 END

// !FUNC 0x0047e230 BEGIN
// !FUNC 0x0047e230 END

// !FUNC 0x004164d0 BEGIN
// !FUNC 0x004164d0 END

// !FUNC 0x004164f0 BEGIN
void CAnim::OnShow(uchar shown) {
    CDSView::OnShow(shown);
    IDSAnim::OnShow(shown);
}
// !FUNC 0x004164f0 END

// !FUNC 0x004171b0 BEGIN
// !FUNC 0x004171b0 END

// !FUNC 0x00419870 BEGIN
CAnim::CAnim() {
    BindOwner(this);
}
// !FUNC 0x00419870 END

// !FUNC 0x00419920 BEGIN
ClassRegEntry* CAnim::GetObjectClassTable() {
    return &DAT_004b3768;
}
// !FUNC 0x00419920 END

// !FUNC 0x00419930 BEGIN
// !FUNC 0x00419930 END

// !FUNC 0x00419940 BEGIN
CAnim::CAnim(int x, int y, IDSVideoSource* source, int flags) : IDSAnim(source, flags) {
    bounds.SetOrigin(x, y);
    BindOwner(this);
}
// !FUNC 0x00419940 END

// !FUNC 0x00419a90 BEGIN
// !FUNC 0x00419a90 END

// !FUNC 0x00419b10 BEGIN
// !FUNC 0x00419b10 END

// !FUNC 0x00419b20 BEGIN
// !FUNC 0x00419b20 END

// !FUNC 0x00419b30 BEGIN
// !FUNC 0x00419b30 END

// !FUNC 0x0041ab30 BEGIN
// !FUNC 0x0041ab30 END

// !FUNC 0x0041ab40 BEGIN
// !FUNC 0x0041ab40 END

// !FUNC 0x0041ab50 BEGIN
// !FUNC 0x0041ab50 END

// !FUNC 0x0041b190 BEGIN
void CAnim::QueuePlayback(void* pauseList) {
    if (!player.IsSuspended())
        PauseEntry::Append(static_cast<CDynPtrArray*>(pauseList), PauseEntry::Video, &player);
}
// !FUNC 0x0041b190 END

// !FUNC 0x0041a7f0 BEGIN
void* CAnim::CreateObject() {
    return new CAnim;
}
// !FUNC 0x0041a7f0 END

// !FUNC 0x00438fb0 BEGIN
void IDSAnim::PauseIfPlaying() {
    if (!player.IsSuspended())
        player.TM_PauseAndStampClock();
}
// !FUNC 0x00438fb0 END

// !FUNC 0x00438fd0 BEGIN
void IDSAnim::SetStopFrame(uint index) {
    player.SetStopFrame(index);
}
// !FUNC 0x00438fd0 END

// !FUNC 0x00438fe0 BEGIN
void IDSAnim::OnShow(uchar shown) {
    if (shown) {
        if (playbackFlags & PlayOnShow)
            player.TM_Play((playbackFlags & Repeat) == Repeat);
    } else {
        PauseIfPlaying();
    }
}
// !FUNC 0x00438fe0 END

// !FUNC 0x00439270 BEGIN
void IDSAnim::BindOwner(CDSObject* object) {
    bitmap = static_cast<IDSBitmap*>(object->CheckedCast(IDSBitmap::InterfaceId));
    owner = static_cast<CDSView*>(object);
    if (player.GetFrame())
        bitmap->SetImage(player.GetFrame());
}
// !FUNC 0x00439270 END
