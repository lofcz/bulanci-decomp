#include "CAnim.h"
#include "CDSClassRegistry.h"
#include "CGameView.h"

ClassRegEntry animClass(CAnim::ClassId, &bitmapClass, CAnim::CreateObject);

CDSInterfaceLink animInterface(&animClass, &animInterfaceType,
    CastClassInterface<CAnim, IDSAnim>);

void CAnim::OnShow(uchar shown) {
    CDSView::OnShow(shown);
    IDSAnim::OnShow(shown);
}

CAnim::CAnim() {
    BindOwner(this);
}

ClassRegEntry* CAnim::GetObjectClassTable() {
    return &animClass;
}

CAnim::CAnim(int x, int y, IDSVideoSource* source, int flags) : IDSAnim(source, flags) {
    bounds.SetOrigin(x, y);
    BindOwner(this);
}

void CAnim::QueuePlayback(void* pauseList) {
    if (!player.IsSuspended())
        PauseEntry::Append(static_cast<CDynPtrArray*>(pauseList), PauseEntry::Video, &player);
}

void* CAnim::CreateObject() {
    return new CAnim;
}

void IDSAnim::PauseIfPlaying() {
    if (!player.IsSuspended())
        player.TM_PauseAndStampClock();
}

void IDSAnim::SetStopFrame(uint index) {
    player.SetStopFrame(index);
}

void IDSAnim::OnShow(uchar shown) {
    if (shown) {
        if (playbackFlags & PlayOnShow)
            player.TM_Play((playbackFlags & Repeat) == Repeat);
    } else {
        PauseIfPlaying();
    }
}

void IDSAnim::BindOwner(CDSObject* object) {
    bitmap = static_cast<IDSBitmap*>(object->CheckedCast(IDSBitmap::InterfaceId));
    owner = static_cast<CDSView*>(object);
    if (player.GetFrame())
        bitmap->SetImage(player.GetFrame());
}
