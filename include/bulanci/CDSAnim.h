#ifndef BULANCI_CDSANIM_H
#define BULANCI_CDSANIM_H

#include "CDSVideoPlayer.h"
#include "CControls.h"

class IDSVideoSource;

class __declspec(novtable) IDSAnim : public IDSInterface {
    friend class CLevelScript;
protected:
    IDSBitmap* bitmap;
    CDSView* owner;
    uint playbackFlags;
    CDSVideoPlayer player;

public:
    enum PlaybackFlags { KeepFlags = -1, PlayOnShow = 1, Repeat = 2 };

    // !DECL 0x0040b830 BEGIN
    virtual CDSClassRegistry* GetInterfaceTypeInfo();
    // !DECL 0x0040b830 END
    IDSAnim() : bitmap(0), owner(0), playbackFlags(0) {}
    // !DECL 0x00439350 BEGIN
    IDSAnim(IDSVideoSource* source, int flags);
    // !DECL 0x00439350 END
    // !DECL 0x00438f90 BEGIN
    void BindSequence(IDSVideoSource* source);
    // !DECL 0x00438f90 END
    // !DECL 0x00439270 BEGIN
    void BindOwner(CDSObject* object);
    // !DECL 0x00439270 END
    // !DECL 0x004391e0 BEGIN
    void SetTrack(int track, int flags, uint* palette);
    // !DECL 0x004391e0 END
    // !DECL 0x00438fe0 BEGIN
    void OnShow(uchar shown);
    // !DECL 0x00438fe0 END
    // !DECL 0x00438fb0 BEGIN
    void PauseIfPlaying();
    // !DECL 0x00438fb0 END
    // !DECL 0x00438fd0 BEGIN
    void SetStopFrame(uint index);
    // !DECL 0x00438fd0 END
    // !DECL 0x004390d0 BEGIN
    void SetTimelineActive(uchar repeat);
    // !DECL 0x004390d0 END
};

STATIC_ASSERT(sizeof(IDSAnim) == 0x58);

class CDSAnim : public CDSBitmap, public IDSAnim {
public:
    enum { ClassId = 0x33 };

    virtual CDSObject* GetOwner();
    virtual void ReleaseObject();
    // !DECL 0x0040b850 BEGIN
    virtual void OnShow(uchar shown);
    // !DECL 0x0040b850 END
    // !DECL 0x00439550 BEGIN
    // !DECL 0x00439550 END
    // !DECL 0x0040b880 BEGIN
    // !DECL 0x0040b880 END
    // !DECL 0x004392a0 BEGIN
    virtual void OnFrameTime(CDSImage::Raster* image, ushort time);
    // !DECL 0x004392a0 END
    // !DECL 0x00439680 BEGIN
    static void* CreateObject();
    // !DECL 0x00439680 END
    // !DECL 0x00439470 BEGIN
    CDSAnim();
    // !DECL 0x00439470 END
    // !DECL 0x00439510 BEGIN
    virtual ClassRegEntry* GetObjectClassTable();
    // !DECL 0x00439510 END
    // !DECL 0x00439560 BEGIN
    CDSAnim(int x, int y, IDSVideoSource* source, int flags);
    // !DECL 0x00439560 END
};

STATIC_ASSERT(sizeof(CDSAnim) == 0xd0);
#endif
