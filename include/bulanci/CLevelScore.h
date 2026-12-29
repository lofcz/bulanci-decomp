#pragma once

#include "CDSChain.h"
#include "CDsString.h"

class CScoreItem;

class CLevelScore : public CDSChained {
    friend class CGame;
    friend class CScore;

    CDsString levelGuid;
    CDSChain scores;

    static int CompareScores(const void* first, const void* second);

public:
    DS_DECLARE_CLASS(CLevelScore);
    enum { ScoreLimit = 6 };

    virtual void Deserialize(IDSStream* stream);
    virtual void Serialize(IDSStream* stream);

    void InitializeDefaultScores();
    CScoreItem* AddPlayerScore(const CDsString& name, int kills, int deaths);
};

C_ASSERT(sizeof(CLevelScore) == 0x28);
