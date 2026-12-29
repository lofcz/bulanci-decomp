#pragma once

#include "CControls.h"
#include "CDSAudioVideoPlayer.h"
#include "CDSDsmFile.h"

class CMovieView : public CDSBitmap {
    struct MovieRef : CDSReference<CDSDsmFile> {
        void Clear();
    };

    MovieRef movie;
    CDSImage::RasterRef poster;
    CDSAudioVideoPlayer* player;

    CMovieView() : player(NULL) {}

    void BroadcastPlayback(ushort eventId) {
        CDSView& owner = *parent;
        owner.SendEvent(CDSEventRecord::Broadcast, eventId, CDSEventRecord::SenderData(this), 0);
    }
public:
    enum { ClassId = 0x80e };
    static ClassRegEntry classInfo;

    void StopPlayback();
    virtual void OnShow(uchar shown);
    virtual void OnEvent(ushort message, uint first, uint second);
    virtual ClassRegEntry* GetObjectClassTable();
    virtual ~CMovieView();
    void StartPlayback(bool loop);
    static void* CreateObject();
    virtual void OnMouseDown(const IDSImage::Point* point, ushort buttons);
    CMovieView(int x, int y, uint fallbackImageId, uint posterId, uint movieId);
};

STATIC_ASSERT(sizeof(CMovieView) == 0x84);
