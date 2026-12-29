#pragma once

#include "CWindow.h"
#include "CDSAudioPlayer.h"
#include "IDSStream.h"

class CGame;

class CScore : public CWindow {
    CDSReference<CDSAudioPlayer> scoreMusic;
    struct RankedPlayer {
        uchar slot;
        int score;
    };

    CScore() {}
public:
    enum { ClassId = 0x7ff };
    static ClassRegEntry classInfo;

    static int __cdecl ComparePlayers(const void* left, const void* right);
    virtual bool OnKeyDown(uchar key, bool systemKey);
    virtual ClassRegEntry* GetObjectClassTable();
    virtual ~CScore();
    static void* __cdecl CreateObject();

    explicit CScore(CGame* game);
};
STATIC_ASSERT(sizeof(CScore) == 0x74);
