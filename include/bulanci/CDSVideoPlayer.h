#pragma once

#include <globals.h>
#include "CDSObject.h"
#include "CDSUpdatedItem.h"
#include "CDSImage.h"
#include "CDSTrackVector.h"

class IDSVideoSource;

class CDSVideoPlayer : public CDSObject, public IDSUpdated {
    static CDSInterfaceLink updatedLink;

    friend class CBulanek;
    friend class CDSAudioVideoPlayer;

    CDSTrackVector tracks;
    int currentTrack;
    CDSImage::RasterRef frame;
    uchar loop;
    bool manualPlayback;
    uint nextFrame;
    uint stopFrame;
    int pauseTimeMs;
    int frameDelayOverrideMs;
public:
    enum { ClassId = 0x31, FrameTimer = 0, UseTrackTiming = -1 };
    static ClassRegEntry classInfo;

    static void* __cdecl CreateObject();
    virtual void ReleaseObject() { delete this; }
    void AddTrackSource(IDSVideoSource* source);
    int CurrentTrack() const { return currentTrack; }
    int CurrentFrame() const { return nextFrame; }
    IDSImage* GetFrame() const { return frame; }
    bool IsSuspended() {
        return (GetEventSlot(FrameTimer)->flags & EventSlot::Suspended) != 0;
    }
    void SeekToFrame(int index);
    int TrackCount() const;
    int FrameCount() const;
    virtual CDSObject* GetOwner() { return this; }
    void SetFrameDelayMs(int delayMs);
    void Pause();
    void SuspendClock();
    void ResumeClock();
    void AdvanceFrame();
    void BeginCurrentTrackPlayback();
    void SetCurrentTrack(int track, char play);
    virtual void OnTimer(uint index);
    virtual ClassRegEntry* GetObjectClassTable();
    virtual ~CDSVideoPlayer();

    void SetStopFrame(uint index);
    void Play(uchar repeat);
    CDSVideoPlayer();
};
STATIC_ASSERT(sizeof(CDSVideoPlayer) == 0x48);
