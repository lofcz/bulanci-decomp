#include "CDSAnim.h"
#include "CDSClassRegistry.h"
#include "Runtime.h"
#include "CDSFlxFile.h"

// !FUNC 0x0047d670 BEGIN
CDSClassRegistry DAT_004b8304(0x13);
// !FUNC 0x0047d670 END

// !FUNC 0x0047ebb0 BEGIN
// Compiler-generated cleanup for DAT_004b8304.
// !FUNC 0x0047ebb0 END

// !FUNC 0x0047d6f0 BEGIN
ClassRegEntry dsAnimClass(0x33, &DAT_004b830c,
    CDSAnim::CreateObject);
// !FUNC 0x0047d6f0 END

// !FUNC 0x0047ebe0 BEGIN
// Compiler-generated cleanup for dsAnimClass.
// !FUNC 0x0047ebe0 END

// !FUNC 0x0047d720 BEGIN
CDSInterfaceLink dsAnimInterface(&dsAnimClass, &DAT_004b8304,
    CastClassInterface<CDSAnim, IDSAnim>);
// !FUNC 0x0047d720 END

// !FUNC 0x0047ebf0 BEGIN
// Compiler-generated cleanup for dsAnimInterface.
// !FUNC 0x0047ebf0 END

// !FUNC 0x00438f10 BEGIN
// CastClassInterface adjusts a non-null CDSAnim to its IDSAnim base.
// !FUNC 0x00438f10 END

// !FUNC 0x0040b830 BEGIN
CDSClassRegistry* IDSAnim::GetInterfaceTypeInfo() {
    return &DAT_004b8304;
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
    playbackFlags &= 2;
    if (repeat)
        playbackFlags |= 2;
    playbackFlags |= 1;
    player.TM_Play(repeat);
}
// !FUNC 0x004390d0 END

// !FUNC 0x004391e0 BEGIN
void IDSAnim::SetTrack(int track, int flags, uint* palette) {
    if (flags != -1)
        playbackFlags = flags;
    if (bitmap && !bitmap->image.image) {
        player.SetCurrentTrack(track, false);
        bitmap->SetImage(player.frame);
        if (palette)
            bitmap->SetPalette(palette);
        player.BeginCurrentTrackPlayback();
    } else {
        player.SetCurrentTrack(track, true);
    }
    if (owner && (static_cast<CDSView*>(owner)->GetFlags() & 0x40) && (playbackFlags & 1))
        player.TM_Play((playbackFlags & 2) == 2);
}
// !FUNC 0x004391e0 END

// !FUNC 0x004392a0 BEGIN
void CDSAnim::OnFrameTime(CDSImage::Raster*, uint time) {
    if (static_cast<ushort>(time) == 0xffff) {
        int count = player.TrackCount();
        SetTrack(Runtime::MSVCRT::_rand() * count / 32768, -1, 0);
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
/* 439470-439508 00098 */
CDSAnim::CDSAnim() {
    BindOwner(this);
}
// !FUNC 0x00439470 END

// !FUNC 0x00439510 BEGIN
/* 439510-439516 00006 */
ClassRegEntry* CDSAnim::GetObjectClassTable() {
    return &dsAnimClass;
}
// !FUNC 0x00439510 END

// !FUNC 0x00439560 BEGIN
/* 439560-43960A 000AA */
CDSAnim::CDSAnim(int x, int y, IDSVideoSource* source, int flags)
    : IDSAnim(source, flags) {
    CDSRect& rect = bounds;
    rect.left = x;
    rect.top = y;
    BindOwner(this);
}
// !FUNC 0x00439560 END

// !FUNC 0x00439680 BEGIN
void* CDSAnim::CreateObject() {
    return new CDSAnim;
}
// !FUNC 0x00439680 END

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
    return reinterpret_cast<CDSObject*>(this);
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

