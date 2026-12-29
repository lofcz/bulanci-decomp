#ifndef BULANCI_CMOVIEVIEW_H
#define BULANCI_CMOVIEVIEW_H

#include "CControls.h"
#include "CDSAudioVideoPlayer.h"
#include "CDSDsmFile.h"

class CMovieView : public CDSBitmap {
    struct MovieRef : CDSStreamReference<CDSDsmFile> {
        void Clear();
    };

    MovieRef movie;
    CDSImage::RasterRef poster;
    CDSAudioVideoPlayer* player;

    CMovieView() : player(NULL) {}

    void BroadcastPlayback(ushort eventId) {
        CDSView& owner = *parent;
        owner.SendEvent(CDSEventRecord::Broadcast, eventId, reinterpret_cast<uint>(this), 0);
    }

public:
    enum { ClassId = 0x80e };

    // !DECL 0x00422630 BEGIN
    void StopPlayback();
    // !DECL 0x00422630 END
    // !DECL 0x00422840 BEGIN
    virtual void OnShow(uchar shown);
    // !DECL 0x00422840 END
    // !DECL 0x00422860 BEGIN
    virtual void OnEvent(ushort message, uint first, uint second);
    // !DECL 0x00422860 END
    // !DECL 0x00422a20 BEGIN
    virtual ClassRegEntry* GetObjectClassTable();
    // !DECL 0x00422a20 END
    // !DECL 0x00422a30 BEGIN
    // !DECL 0x00422a30 END
    // !DECL 0x00422a40 BEGIN
    // !DECL 0x00422a40 END
    // !DECL 0x00422a50 BEGIN
    // !DECL 0x00422a50 END
    // !DECL 0x00422a60 BEGIN
    // !DECL 0x00422a60 END
    // !DECL 0x00422cb0 BEGIN
    virtual ~CMovieView();
    // !DECL 0x00422cb0 END
    // !DECL 0x00422d50 BEGIN
    void StartPlayback(uchar loop);
    // !DECL 0x00422d50 END
    // !DECL 0x00422e30 BEGIN
    static void* CreateObject();
    // !DECL 0x00422e30 END
    // !DECL 0x00422ee0 BEGIN
    // !DECL 0x00422ee0 END
    // !DECL 0x004231a0 BEGIN
    virtual void OnMouseDown(const int* point, ushort buttons);
    // !DECL 0x004231a0 END
    // !DECL 0x004236a0 BEGIN
    CMovieView(int x, int y, uint fallbackImageId, uint posterId, uint movieId);
    // !DECL 0x004236a0 END
    // !DECL 0x00423787 BEGIN
    // !DECL 0x00423787 END
    // !DECL 0x004237b0 BEGIN
    // !DECL 0x004237b0 END
};

STATIC_ASSERT(sizeof(CMovieView) == 0x84);
#endif
