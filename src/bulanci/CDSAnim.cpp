#include "CDSAnim.h"
#include "CDSClassRegistry.h"
#include "IDSVideoSource.h"
#include <stdlib.h>

ClassRegEntry CDSAnim::classInfo(ClassId, &CDSBitmap::classInfo, CreateObject);

CDSInterfaceLink dsAnimInterface(&CDSAnim::classInfo, &IDSAnim::interfaceInfo,
    CastClassInterface<CDSAnim, IDSAnim>);

CDSClassRegistry* IDSAnim::GetInterfaceTypeInfo() {
    return &interfaceInfo;
}

void IDSAnim::BindSequence(IDSVideoSource* source) {
    source->CloseStream();
    player.AddTrackSource(source);
}

void IDSAnim::SetTimelineActive(uchar repeat) {
    PauseIfPlaying();
    playbackFlags &= Repeat;
    if (repeat)
        playbackFlags |= Repeat;
    playbackFlags |= PlayOnShow;
    player.Play(repeat);
}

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
        player.Play((playbackFlags & Repeat) == Repeat);
}

void CDSAnim::OnFrameTime(CDSImage::Raster*, ushort time) {
    if (time == ODSImage::EndOfTrack) {
        int count = player.TrackCount();
        SetTrack(rand() * count / (RAND_MAX + 1), KeepFlags, 0);
    }
}

IDSAnim::IDSAnim(IDSVideoSource* source, int flags) {
    owner = 0;
    bitmap = 0;
    if (source) {
        BindSequence(source);
        SetTrack(0, flags, 0);
    }
}

CDSAnim::CDSAnim() {
    BindOwner(this);
}

ClassRegEntry* CDSAnim::GetObjectClassTable() {
    return &classInfo;
}

CDSAnim::CDSAnim(int x, int y, IDSVideoSource* source, int flags)
    : IDSAnim(source, flags) {
    bounds.SetOrigin(x, y);
    BindOwner(this);
}

void* CDSAnim::CreateObject() {
    return new CDSAnim;
}

CDSObject* CDSAnim::GetOwner() {
    return this;
}

void CDSAnim::ReleaseObject() {
    delete this;
}

void CDSAnim::OnShow(uchar shown) {
    CDSView::OnShow(shown);
    IDSAnim::OnShow(shown);
}
