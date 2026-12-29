#pragma once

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

    static int __cdecl ComparePlayers(const void* left, const void* right);
    virtual bool CDSView_OnKeyDown(uchar key, bool systemKey);
    virtual ClassRegEntry* GetObjectClassTable();
    virtual ~CScore();
    static void* __cdecl Create();

    explicit CScore(CGame* game);
};
STATIC_ASSERT(sizeof(CScore) == 0x74);
