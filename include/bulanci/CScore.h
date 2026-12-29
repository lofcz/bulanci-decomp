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
    DS_DECLARE_CLASS(0x7ff);

    static int __cdecl ComparePlayers(const void* left, const void* right);
    virtual bool OnKeyDown(uchar key, bool systemKey);
    virtual ClassRegEntry* GetObjectClassTable();
    virtual ~CScore();

    explicit CScore(CGame* game);
};
C_ASSERT(sizeof(CScore) == 0x74);
