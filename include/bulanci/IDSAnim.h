#pragma once

#include "CDSVideoPlayer.h"
#include "IDSInterface.h"

class IDSBitmap;
class CDSView;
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
    IDSAnim() : bitmap(NULL), owner(NULL), playbackFlags(0) {}
    IDSAnim(IDSVideoSource* source, int flags);
    void BindSequence(IDSVideoSource* source);
    void BindOwner(CDSObject* object);
    void SetTrack(int track, int flags, uint* palette);
    void OnShow(bool shown);
    void PauseIfPlaying();
    void SetStopFrame(uint index);
    void SeekToFrame(int frame) { player.SeekToFrame(frame); }
    bool IsPlaying() {
        typedef IDSUpdated::EventSlot EventSlot;
        EventSlot* slot = player.GetEventSlot(CDSVideoPlayer::FrameTimer);
        return (slot->flags & EventSlot::Suspended) != EventSlot::Suspended;
    }
    void Play(bool repeat);
};

C_ASSERT(sizeof(IDSAnim) == 0x58);
