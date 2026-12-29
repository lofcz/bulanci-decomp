#ifndef _C_D_S_VIDEO_PLAYER
#define _C_D_S_VIDEO_PLAYER

#include <globals.h>
#include "CDSObject.h"
#include "CDSUpdatedItem.h"
#include "CDSImage.h"

class CDSVideoPlayer : public CDSObject::VirtualBase, public IDSUpdated {
    friend class CBulanek;
    friend class CDSAudioVideoPlayer;
    friend class IDSAnim;
    struct TrackEntry;
    struct Track {
        struct Vtable {
            const void* unknown00[6];
            void (__thiscall *begin)(Track*, TrackEntry* entry, CDSImage::Raster* image);
            void (__thiscall *advance)(Track*, TrackEntry* entry, CDSImage::Raster* image);
            const void* unknown20;
            CDSImage::Raster* (__thiscall *createRaster)(Track*);
        };
        const Vtable* vtable;
        int width, height, format;
        uint durationMs, frameCount;
        uint FrameTime(uint index) const { return index * durationMs / frameCount; }
    };
    struct TrackEntry {
        uint id;
        Track* track;
    };
    TrackEntry* tracks;
    int capacity;
    int count;
    int growth;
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
    virtual char** GetObjectClassTable();
    virtual void ReleaseObject();
	// !DECL 0x00439e00 BEGIN
	/* 439E00 */ void AddTrackSource(void* source);
	// !DECL 0x00439e00 END
    int CurrentTrack() const { return currentTrack; }
    int CurrentFrame() const { return frameIndex; }
    int TrackCount() const;
    virtual uchar* GetInterfaceTypeInfo();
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
	/* 439D10 */ uchar* CDSVideoPlayer_GetTypeInfo();
	// !DECL 0x00439d10 END
	// !DECL 0x00439d20 BEGIN
	/* 439D20 */ uchar CDSVideoPlayer_DtorScalar(uchar param_1);
	// !DECL 0x00439d20 END
	// !DECL 0x00439d30 BEGIN
	/* 439D30 */ virtual ~CDSVideoPlayer();
	// !DECL 0x00439d30 END
	// !DECL 0x00439fc0 BEGIN
	/* 439FC0 */ void* CDSVideoPlayer_ScalarDeletingDtor(uchar param_1);
	// !DECL 0x00439fc0 END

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
