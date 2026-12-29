#ifndef _C_D_S_VIDEO_PLAYER
#define _C_D_S_VIDEO_PLAYER

#include <globals.h>
#include "CDSObject.h"
#include "CDSUpdatedItem.h"
#include "CDSImage.h"
#include "CDSTrackVector.h"

class IDSVideoSource;

class CDSVideoPlayer : public CDSObject, public IDSUpdated {
    friend class CBulanek;
    friend class CDSAudioVideoPlayer;
    friend class IDSAnim;
    friend class CGunMouse;
    CDSTrackVector tracks;
    int currentTrack;
    CDSImage::RasterRef frame;
    uchar loop;
    uchar paused;
    uchar unknown36[2];
    uint frameIndex;
    uint stopFrame;
    int pauseTime;
    int frameDelayOverride;
public:
    // !DECL 0x00439f50 BEGIN
    /* 439F50 */ static void* __cdecl CreateObject();
    // !DECL 0x00439f50 END
    virtual void ReleaseObject();
	// !DECL 0x00439e00 BEGIN
	/* 439E00 */ void AddTrackSource(IDSVideoSource* source);
	// !DECL 0x00439e00 END
    int CurrentTrack() const { return currentTrack; }
    int CurrentFrame() const { return frameIndex; }
    IDSImage* GetFrame() const { return frame; }
	// !DECL 0x00439a30 BEGIN
	/* 439A30 */ void SeekToFrame(int index);
	// !DECL 0x00439a30 END
    int TrackCount() const;
    // !DECL 0x00439990 BEGIN
    /* 439990 */ int FrameCount() const;
    // !DECL 0x00439990 END
    virtual CDSClassRegistry* GetInterfaceTypeInfo();
    virtual CDSObject* GetOwner();
	// !DECL 0x00439720 BEGIN
	/* 439720 */ void TM_SetFrameDelayOverrideMs(int delayMs);
	// !DECL 0x00439720 END
	// !DECL 0x00439840 BEGIN
	/* 439840 */ void TM_PauseAndStampClock();
	// !DECL 0x00439840 END
	// !DECL 0x00439880 BEGIN
	/* 439880 */ void SuspendClock();
	// !DECL 0x00439880 END
	// !DECL 0x00439970 BEGIN
	/* 439970 */ void ResumeClock();
	// !DECL 0x00439970 END
	// !DECL 0x004399b0 BEGIN
	/* 4399B0 */ void AdvanceFrame();
	// !DECL 0x004399b0 END
	// !DECL 0x00439b40 BEGIN
	/* 439B40 */ void BeginCurrentTrackPlayback();
	// !DECL 0x00439b40 END
	// !DECL 0x00439eb0 BEGIN
	/* 439EB0 */ void SetCurrentTrack(int track, char play);
	// !DECL 0x00439eb0 END
	// !DECL 0x00439b90 BEGIN
	/* 439B90 */ virtual void OnTimer(uint index);
	// !DECL 0x00439b90 END
	// !DECL 0x00439d10 BEGIN
	/* 439D10 */ virtual ClassRegEntry* GetObjectClassTable();
	// !DECL 0x00439d10 END
	// !DECL 0x00439d30 BEGIN
	/* 439D30 */ virtual ~CDSVideoPlayer();
	// !DECL 0x00439d30 END

	// !DECL 0x00439710 BEGIN
	/* 439710 */ void SetStopFrame(uint index);
	// !DECL 0x00439710 END
	// !DECL 0x00439940 BEGIN
	/* 439940 */ void TM_Play(uchar repeat);
	// !DECL 0x00439940 END
	// !DECL 0x00439c70 BEGIN
	/* 439C70 */ CDSVideoPlayer();
	// !DECL 0x00439c70 END
};
STATIC_ASSERT(sizeof(CDSVideoPlayer) == 0x48);

#endif
