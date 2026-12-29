#pragma once

#include "CDSAudioPlayer.h"
#include "CDSVideoPlayer.h"

class IDSEventHandler;
class IDSVideoSource;

class CDSAudioVideoPlayer : public CDSObject {
    CDSStreamReference<CDSAudioPlayer> audio;
    CDSVideoPlayer video;
public:
    enum { ClassId = 0x4a };

    virtual CDSObject* GetOwner() { return this; }
    void CDSAudioVideoPlayer_SetupTrack(IDSAudioSource* source, IDSVideoSource* track,
                                       IDSEventHandler* receiver, uint channel);
    void CDSAudioVideoPlayer_Play(uchar loop);
    void CDSAudioVideoPlayer_Stop();
    virtual ~CDSAudioVideoPlayer();
    virtual ClassRegEntry* GetObjectClassTable();
    CDSAudioVideoPlayer();
    static void* __cdecl CreateObject();

    CDSImage::Raster* GetFrame() const { return video.GetFrame(); }
    virtual void ReleaseObject() { delete this; }
};

STATIC_ASSERT(sizeof(CDSAudioVideoPlayer) == 0x50);
