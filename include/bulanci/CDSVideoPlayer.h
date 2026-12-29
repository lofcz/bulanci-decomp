#ifndef BULANCI_CDSVIDEOPLAYER_H
#define BULANCI_CDSVIDEOPLAYER_H

#include <globals.h>
#include "CDSObject.h"
#include "CDSUpdatedItem.h"
#include "CDSImage.h"
#include "CDSTrackVector.h"

class IDSVideoSource;

class CDSVideoPlayer : public CDSObject, public IDSUpdated {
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

    // !DECL 0x00439f50 BEGIN
    static void* __cdecl CreateObject();
    // !DECL 0x00439f50 END
    virtual void ReleaseObject() { delete this; }
    // !DECL 0x00439e00 BEGIN
    void AddTrackSource(IDSVideoSource* source);
    // !DECL 0x00439e00 END
    int CurrentTrack() const { return currentTrack; }
    int CurrentFrame() const { return nextFrame; }
    IDSImage* GetFrame() const { return frame; }
    bool IsSuspended() {
        return (Scheduler_GetEventSlot(FrameTimer)->flags & EventSlot::Suspended) != 0;
    }
    // !DECL 0x00439a30 BEGIN
    void SeekToFrame(int index);
    // !DECL 0x00439a30 END
    int TrackCount() const;
    // !DECL 0x00439990 BEGIN
    int FrameCount() const;
    // !DECL 0x00439990 END
    virtual CDSObject* GetOwner() { return this; }
    // !DECL 0x00439720 BEGIN
    void TM_SetFrameDelayOverrideMs(int delayMs);
    // !DECL 0x00439720 END
    // !DECL 0x00439840 BEGIN
    void TM_PauseAndStampClock();
    // !DECL 0x00439840 END
    // !DECL 0x00439880 BEGIN
    void SuspendClock();
    // !DECL 0x00439880 END
    // !DECL 0x00439970 BEGIN
    void ResumeClock();
    // !DECL 0x00439970 END
    // !DECL 0x004399b0 BEGIN
    void AdvanceFrame();
    // !DECL 0x004399b0 END
    // !DECL 0x00439b40 BEGIN
    void BeginCurrentTrackPlayback();
    // !DECL 0x00439b40 END
    // !DECL 0x00439eb0 BEGIN
    void SetCurrentTrack(int track, char play);
    // !DECL 0x00439eb0 END
    // !DECL 0x00439b90 BEGIN
    virtual void OnTimer(uint index);
    // !DECL 0x00439b90 END
    // !DECL 0x00439d10 BEGIN
    virtual ClassRegEntry* GetObjectClassTable();
    // !DECL 0x00439d10 END
    // !DECL 0x00439d30 BEGIN
    virtual ~CDSVideoPlayer();
    // !DECL 0x00439d30 END

    // !DECL 0x00439710 BEGIN
    void SetStopFrame(uint index);
    // !DECL 0x00439710 END
    // !DECL 0x00439940 BEGIN
    void TM_Play(uchar repeat);
    // !DECL 0x00439940 END
    // !DECL 0x00439c70 BEGIN
    CDSVideoPlayer();
    // !DECL 0x00439c70 END
};
STATIC_ASSERT(sizeof(CDSVideoPlayer) == 0x48);

#endif
