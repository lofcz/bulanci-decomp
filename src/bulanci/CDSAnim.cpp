#include "CDSAnim.h"
#include "CDSClassRegistry.h"
#include "CDSFlxFile.h"
#include <stdlib.h>

// !FUNC 0x0047d6f0 BEGIN
ClassRegEntry dsAnimClass(CDSAnim::ClassId, &dsBitmapClass, CDSAnim::CreateObject);
// !FUNC 0x0047d6f0 END

// !FUNC 0x0047ebe0 BEGIN
// !FUNC 0x0047ebe0 END

// !FUNC 0x0047d720 BEGIN
CDSInterfaceLink dsAnimInterface(&dsAnimClass, &animInterfaceType,
    CastClassInterface<CDSAnim, IDSAnim>);
// !FUNC 0x0047d720 END

// !FUNC 0x0047ebf0 BEGIN
// !FUNC 0x0047ebf0 END

// !FUNC 0x00438f10 BEGIN
// !FUNC 0x00438f10 END

// !FUNC 0x0040b830 BEGIN
CDSClassRegistry* IDSAnim::GetInterfaceTypeInfo() {
    return &animInterfaceType;
}
// !FUNC 0x0040b830 END

// !FUNC 0x00438f90 BEGIN
void IDSAnim::BindSequence(IDSVideoSource* source) {
    source->CloseStream();
    player.AddTrackSource(source);
}
// !FUNC 0x00438f90 END

// !FUNC 0x004390d0 BEGIN
void IDSAnim::SetTimelineActive(uchar repeat) {
    PauseIfPlaying();
    playbackFlags &= Repeat;
    if (repeat)
        playbackFlags |= Repeat;
    playbackFlags |= PlayOnShow;
    player.TM_Play(repeat);
}
// !FUNC 0x004390d0 END

// !FUNC 0x004391e0 BEGIN
void IDSAnim::SetTrack(int track, int flags, uint* palette) {
    if (flags != KeepFlags)
        playbackFlags = flags;
    if (bitmap && !bitmap->GetImage()) {
        player.SetCurrentTrack(track, false);
        bitmap->SetImage(player.GetFrame());
        if (palette)
            bitmap->SetPalette(palette);
        player.BeginCurrentTrackPlayback();
    } else {
        player.SetCurrentTrack(track, true);
    }
    if (owner && (owner->GetFlags() & CDSView::Attached) && (playbackFlags & PlayOnShow))
        player.TM_Play((playbackFlags & Repeat) == Repeat);
}
// !FUNC 0x004391e0 END

// !FUNC 0x004392a0 BEGIN
void CDSAnim::OnFrameTime(CDSImage::Raster*, ushort time) {
    if (time == ODSImage::EndOfTrack) {
        int count = player.TrackCount();
        SetTrack(rand() * count / (RAND_MAX + 1), KeepFlags, 0);
    }
}
// !FUNC 0x004392a0 END

// !FUNC 0x00439350 BEGIN
IDSAnim::IDSAnim(IDSVideoSource* source, int flags) {
    owner = 0;
    bitmap = 0;
    if (source) {
        BindSequence(source);
        SetTrack(0, flags, 0);
    }
}
// !FUNC 0x00439350 END

// !FUNC 0x00439470 BEGIN
CDSAnim::CDSAnim() {
    BindOwner(this);
}
// !FUNC 0x00439470 END

// !FUNC 0x00439510 BEGIN
ClassRegEntry* CDSAnim::GetObjectClassTable() {
    return &dsAnimClass;
}
// !FUNC 0x00439510 END

// !FUNC 0x00439560 BEGIN
CDSAnim::CDSAnim(int x, int y, IDSVideoSource* source, int flags)
    : IDSAnim(source, flags) {
    bounds.SetOrigin(x, y);
    BindOwner(this);
}
// !FUNC 0x00439560 END

// !FUNC 0x00439680 BEGIN
void* CDSAnim::CreateObject() {
    return new CDSAnim;
}
// !FUNC 0x00439680 END

// !FUNC 0x0040ad10 BEGIN
// !FUNC 0x0040ad10 END

// !FUNC 0x0040ad20 BEGIN
// !FUNC 0x0040ad20 END

// !FUNC 0x004396f0 BEGIN
// !FUNC 0x004396f0 END

// !FUNC 0x0040b8a0 BEGIN
// !FUNC 0x0040b8a0 END

// !FUNC 0x0040b890 BEGIN
// !FUNC 0x0040b890 END

// !FUNC 0x00439530 BEGIN
// !FUNC 0x00439530 END

// !FUNC 0x00439520 BEGIN
// !FUNC 0x00439520 END

// !FUNC 0x00439540 BEGIN
// !FUNC 0x00439540 END

CDSObject* CDSAnim::GetOwner() {
    return this;
}

void CDSAnim::ReleaseObject() {
    delete this;
}

// !FUNC 0x00439550 BEGIN
// !FUNC 0x00439550 END

// !FUNC 0x0040b880 BEGIN
// !FUNC 0x0040b880 END

// !FUNC 0x0040b850 BEGIN
void CDSAnim::OnShow(uchar shown) {
    CDSView::OnShow(shown);
    IDSAnim::OnShow(shown);
}
// !FUNC 0x0040b850 END

