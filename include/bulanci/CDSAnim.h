#pragma once

#include "CDSVideoPlayer.h"
#include "CControls.h"

class IDSVideoSource;

class __declspec(novtable) IDSAnim : public IDSInterface {
protected:
    IDSBitmap* bitmap;
    CDSView* owner;
    uint playbackFlags;
    CDSVideoPlayer player;
public:
    enum { InterfaceId = 0x13 };
    static CDSClassRegistry interfaceInfo;
    enum PlaybackFlags { KeepFlags = -1, PlayOnShow = 1, Repeat = 2 };

    virtual CDSClassRegistry* GetInterfaceTypeInfo();
    IDSAnim() : bitmap(0), owner(0), playbackFlags(0) {}
    IDSAnim(IDSVideoSource* source, int flags);
    void BindSequence(IDSVideoSource* source);
    void BindOwner(CDSObject* object);
    void SetTrack(int track, int flags, uint* palette);
    void OnShow(uchar shown);
    void PauseIfPlaying();
    void SetStopFrame(uint index);
    void SeekToFrame(int frame) { player.SeekToFrame(frame); }
    bool IsPlaying() {
        typedef IDSUpdated::EventSlot EventSlot;
        EventSlot* slot = player.GetEventSlot(CDSVideoPlayer::FrameTimer);
        return (slot->flags & EventSlot::Suspended) != EventSlot::Suspended;
    }
    void SetTimelineActive(uchar repeat);
};

STATIC_ASSERT(sizeof(IDSAnim) == 0x58);

class CDSAnim : public CDSBitmap, public IDSAnim {
    static CDSInterfaceLink animLink;

public:
    enum { ClassId = 0x33 };
    static ClassRegEntry classInfo;

    virtual CDSObject* GetOwner();
    virtual void ReleaseObject();
    virtual void OnShow(uchar shown);
    virtual void OnFrameMarker(CDSImage::Raster* image, ushort marker);
    static void* CreateObject();
    CDSAnim();
    virtual ClassRegEntry* GetObjectClassTable();
    CDSAnim(int x, int y, IDSVideoSource* source, int flags);
};

STATIC_ASSERT(sizeof(CDSAnim) == 0xd0);
