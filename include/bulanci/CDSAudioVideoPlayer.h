#pragma once

#include "CDSAudioPlayer.h"
#include "CDSVideoPlayer.h"

class IDSEventHandler;
class IDSVideoSource;

class CDSAudioVideoPlayer : public CDSObject {
    CDSReference<CDSAudioPlayer> audio;
    CDSVideoPlayer video;

public:
    DS_DECLARE_CLASS(0x4a);

    virtual CDSObject* GetOwner() { return this; }
    void SetupTrack(IDSAudioSource* source, IDSVideoSource* track, IDSEventHandler* receiver, uint channel);
    void Play(bool loop);
    void Stop();
    virtual ~CDSAudioVideoPlayer();
    virtual ClassRegEntry* GetObjectClassTable();
    CDSAudioVideoPlayer();

    CDSImage::Raster* GetFrame() const { return video.GetFrame(); }
    virtual void ReleaseObject() { delete this; }
};

C_ASSERT(sizeof(CDSAudioVideoPlayer) == 0x50);
