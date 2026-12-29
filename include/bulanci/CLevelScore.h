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
    enum { ClassId = 0x813, ScoreLimit = 6 };
    static ClassRegEntry classInfo;

    virtual void Deserialize(IDSStream* stream);
    virtual ClassRegEntry* GetObjectClassTable();
    virtual void Serialize(IDSStream* stream);
    static void* CreateObject();

    void InitializeDefaultScores();
    CScoreItem* AddPlayerScore(const CDsString& name, int kills, int deaths);
};

STATIC_ASSERT(sizeof(CLevelScore) == 0x28);
