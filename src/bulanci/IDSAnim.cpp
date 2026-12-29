#include "IDSAnim.h"
#include "CDSClassRegistry.h"
#include "IDSBitmap.h"
#include "CDSView.h"
#include "IDSVideoSource.h"

CDSClassRegistry IDSAnim::interfaceInfo(InterfaceId);

CDSClassRegistry* IDSAnim::GetInterfaceTypeInfo() {
    return &interfaceInfo;
}

IDSAnim::IDSAnim(IDSVideoSource* source, int flags) {
    owner = NULL;
    bitmap = NULL;
    if (source) {
        BindSequence(source);
        SetTrack(0, flags, NULL);
    }
}

void IDSAnim::BindOwner(CDSObject* object) {
    bitmap = object->CheckedCast<IDSBitmap>();
    owner = static_cast<CDSView*>(object);
    if (player.GetFrame())
        bitmap->SetImage(player.GetFrame());
}

void IDSAnim::BindSequence(IDSVideoSource* source) {
    source->CloseStream();
    player.AddTrackSource(source);
}

void IDSAnim::SetTrack(int track, int flags, uint* palette) {
    if (flags != KeepFlags)
        playbackFlags = flags;
    if (bitmap && !bitmap->GetImage()) {
        player.SetCurrentTrack(track, false);
        bitmap->SetImage(player.GetFrame());
        if (palette)
            bitmap->SetPalette(palette);
        player.ResetTrack();
    } else {
        player.SetCurrentTrack(track, true);
    }
    if (owner && (owner->GetFlags() & CDSView::Attached) && (playbackFlags & PlayOnShow))
        player.Play((playbackFlags & Repeat) == Repeat);
}

void IDSAnim::Play(bool repeat) {
    PauseIfPlaying();
    playbackFlags &= Repeat;
    if (repeat)
        playbackFlags |= Repeat;
    playbackFlags |= PlayOnShow;
    player.Play(repeat);
}

void IDSAnim::PauseIfPlaying() {
    if (!player.IsSuspended())
        player.Pause();
}

void IDSAnim::SetStopFrame(uint index) {
    player.SetStopFrame(index);
}

void IDSAnim::OnShow(bool shown) {
    if (shown) {
        if (playbackFlags & PlayOnShow)
            player.Play((playbackFlags & Repeat) == Repeat);
    } else {
        PauseIfPlaying();
    }
}
