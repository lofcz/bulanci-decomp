#pragma once

#include "CDSAudioPlayer.h"
#include "CDSVideoPlayer.h"

class IDSEventHandler;
class IDSVideoSource;

class CDSAudioVideoPlayer : public CDSObject {
    CDSReference<CDSAudioPlayer> audio;
    CDSVideoPlayer video;
public:
    enum { ClassId = 0x4a };
    static ClassRegEntry classInfo;

    virtual CDSObject* GetOwner() { return this; }
    void SetupTrack(IDSAudioSource* source, IDSVideoSource* track,
                    IDSEventHandler* receiver, uint channel);
    void Play(bool loop);
    void Stop();
    virtual ~CDSAudioVideoPlayer();
    virtual ClassRegEntry* GetObjectClassTable();
    CDSAudioVideoPlayer();
    static void* __cdecl CreateObject();

    CDSImage::Raster* GetFrame() const { return video.GetFrame(); }
    virtual void ReleaseObject() { delete this; }
};

STATIC_ASSERT(sizeof(CDSAudioVideoPlayer) == 0x50);
