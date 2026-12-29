#ifndef _C_D_S_AUDIO_VIDEO_PLAYER
#define _C_D_S_AUDIO_VIDEO_PLAYER

#include "CDSAudioPlayer.h"
#include "CDSVideoPlayer.h"

class IDSEventHandler;
class IDSVideoSource;

class CDSAudioVideoPlayer : public CDSObject {
    struct AudioReference {
        CDSAudioPlayer* player;

        AudioReference() : player(0) {}
        ~AudioReference() {
            if (player)
                player->ReleaseObject();
        }
        CDSAudioPlayer* operator->() const { return player; }
        void operator=(CDSAudioPlayer* replacement) {
            if (player)
                player->ReleaseObject();
            player = replacement;
        }
    };

    AudioReference audio;
    CDSVideoPlayer video;

public:
    virtual CDSObject* GetOwner() { return this; }
    // !DECL 0x0043bba0 BEGIN
    void CDSAudioVideoPlayer_SetupTrack(IDSAudioSource* source, IDSVideoSource* track, IDSEventHandler* receiver, uint channel);
    // !DECL 0x0043bba0 END
    // !DECL 0x0043bbf0 BEGIN
    void CDSAudioVideoPlayer_Play(uchar loop);
    // !DECL 0x0043bbf0 END
    // !DECL 0x0043bc00 BEGIN
    void CDSAudioVideoPlayer_Stop();
    // !DECL 0x0043bc00 END
    // !DECL 0x0043bc10 BEGIN
    virtual ~CDSAudioVideoPlayer();
    // !DECL 0x0043bc10 END
    // !DECL 0x0043bc90 BEGIN
    virtual ClassRegEntry* GetObjectClassTable();
    // !DECL 0x0043bc90 END
    // !DECL 0x0043bca0 BEGIN
    CDSAudioVideoPlayer();
    // !DECL 0x0043bca0 END
    // !DECL 0x0043bd40 BEGIN
    // VC8 generates the scalar deleting destructor.
    // !DECL 0x0043bd40 END
    // !DECL 0x0043bd60 BEGIN
    static void* __cdecl CreateObject();
    // !DECL 0x0043bd60 END

    CDSImage::Raster* GetFrame() const { return video.GetFrame(); }
    virtual void ReleaseObject() { delete this; }
};

STATIC_ASSERT(sizeof(CDSAudioVideoPlayer) == 0x50);

#endif
