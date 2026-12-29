#ifndef BULANCI_CSCORE_H
#define BULANCI_CSCORE_H

#include "CWindow.h"
#include "CDSAudioPlayer.h"
#include "IDSStream.h"

class CScore : public CWindow {
    CDSStreamReference<CDSAudioPlayer> scoreMusic;
    struct RankedPlayer {
        uchar slot;
        int score;
    };

    CScore() {}

public:
    enum { ClassId = 0x7ff };

    // !DECL 0x0040abd0 BEGIN
    static int __cdecl ComparePlayers(const void* left, const void* right);
    // !DECL 0x0040abd0 END
    // !DECL 0x0040abe0 BEGIN
    virtual bool CDSView_OnKeyDown(uchar key, bool systemKey);
    // !DECL 0x0040abe0 END
    // !DECL 0x0040bdd0 BEGIN
    virtual ClassRegEntry* GetObjectClassTable();
    // !DECL 0x0040bdd0 END
    // !DECL 0x0040bde0 BEGIN
    // !DECL 0x0040bde0 END
    // !DECL 0x0040bdf0 BEGIN
    // !DECL 0x0040bdf0 END
    // !DECL 0x0040be00 BEGIN
    // !DECL 0x0040be00 END
    // !DECL 0x0040e120 BEGIN
    virtual ~CScore();
    // !DECL 0x0040e120 END
    // !DECL 0x0040efd0 BEGIN
    static void* __cdecl Create();
    // !DECL 0x0040efd0 END
    // !DECL 0x0040f070 BEGIN
    // !DECL 0x0040f070 END

    // !DECL 0x00411010 BEGIN
    explicit CScore(CGame* game);
    // !DECL 0x00411010 END
};
STATIC_ASSERT(sizeof(CScore) == 0x74);

#endif
