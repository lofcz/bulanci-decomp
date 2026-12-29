#ifndef BULANCI_CLEVELSCORE_H
#define BULANCI_CLEVELSCORE_H

#include "CDSChain.h"
#include "CDsString.h"

class CLevelScore : public CDSChained {
    friend class CGame;
    friend class CScore;

    CDsString levelName;
    CDSChain scores;

    // !DECL 0x00408fd0 BEGIN
    static int CompareScores(const void* first, const void* second);
    // !DECL 0x00408fd0 END

public:
    enum { ClassId = 0x813, ScoreLimit = 6 };

    // !DECL 0x00409050 BEGIN
    virtual void Deserialize(IDSStream* stream);
    // !DECL 0x00409050 END
    // !DECL 0x00409310 BEGIN
    virtual ClassRegEntry* GetObjectClassTable();
    // !DECL 0x00409310 END
    // !DECL 0x00409320 BEGIN
    // !DECL 0x00409320 END
    // !DECL 0x00409330 BEGIN
    // !DECL 0x00409330 END
    // !DECL 0x00409690 BEGIN
    virtual void Serialize(IDSStream* stream);
    // !DECL 0x00409690 END
    // !DECL 0x004099f0 BEGIN
    static void* CreateObject();
    // !DECL 0x004099f0 END
    // !DECL 0x00409a40 BEGIN
    // !DECL 0x00409a40 END

    // !DECL 0x00409620 BEGIN
    void InitializeDefaultScores();
    // !DECL 0x00409620 END
    // !DECL 0x00409b10 BEGIN
    CScoreItem* AddPlayerScore(const CDsString& name, int kills, int deaths);
    // !DECL 0x00409b10 END
};

STATIC_ASSERT(sizeof(CLevelScore) == 0x28);

#endif
