#include "CLevelScore.h"
#include "CDSClassRegistry.h"
#include "CScoreItem.h"
#include "IDSStream.h"

static const wchar_t* defaultPlayerNames[CLevelScore::ScoreLimit] = {
    L"\u017dezl\u00edk", L"Kapsl\u00edk", L"\u010cmel\u00edk", L"Uhl\u00edk", L"Ter\u010d\u00edk", L"Cval\u00edk"
};
static const int defaultKills[CLevelScore::ScoreLimit] = { 30, 25, 20, 15, 10, 5 };
static const int defaultDeaths[CLevelScore::ScoreLimit] = { 10, 10, 10, 10, 10, 10 };

// !FUNC 0x0047b500 BEGIN
ClassRegEntry levelScoreClass(CLevelScore::ClassId, &chainedClass, CLevelScore::CreateObject);
// !FUNC 0x0047b500 END

// !FUNC 0x0047dff0 BEGIN
// !FUNC 0x0047dff0 END

// !FUNC 0x00408fd0 BEGIN
int CLevelScore::CompareScores(const void* first, const void* second) {
    const CScoreItem* left = *static_cast<const CScoreItem* const*>(first);
    const CScoreItem* right = *static_cast<const CScoreItem* const*>(second);
    return right->NetScore() - left->NetScore();
}
// !FUNC 0x00408fd0 END

// !FUNC 0x00409050 BEGIN
void CLevelScore::Deserialize(IDSStream* stream) {
    levelName.Read(stream);
    scores.Deserialize(stream);
}
// !FUNC 0x00409050 END

// !FUNC 0x00409310 BEGIN
ClassRegEntry* CLevelScore::GetObjectClassTable() {
    return &levelScoreClass;
}
// !FUNC 0x00409310 END

// !FUNC 0x00409320 BEGIN
// !FUNC 0x00409320 END

// !FUNC 0x00409330 BEGIN
// !FUNC 0x00409330 END

// !FUNC 0x00409690 BEGIN
void CLevelScore::Serialize(IDSStream* stream) {
    stream->WriteString(levelName);
    scores.Serialize(stream);
}
// !FUNC 0x00409690 END

// !FUNC 0x004099f0 BEGIN
void* CLevelScore::CreateObject() {
    return new CLevelScore;
}
// !FUNC 0x004099f0 END

// !FUNC 0x00409a40 BEGIN
// !FUNC 0x00409a40 END

// !FUNC 0x00409620 BEGIN
void CLevelScore::InitializeDefaultScores() {
    for (uint i = 0; i < ScoreLimit; ++i) {
        CScoreItem* item = new CScoreItem;
        item->name.Assign(defaultPlayerNames[i]);
        item->kills = defaultKills[i];
        item->deaths = defaultDeaths[i];
        scores.Append(item);
    }
}
// !FUNC 0x00409620 END

// !FUNC 0x00409b10 BEGIN
CScoreItem* CLevelScore::AddPlayerScore(const CDsString& name, int kills, int deaths) {
    if (!scores.GetFirst())
        InitializeDefaultScores();
    CScoreItem* item = new CScoreItem;
    CScoreItem* retained = item;
    item->name = name;
    item->deaths = deaths;
    item->kills = kills;
    scores.Append(item);
    scores.Sort(CompareScores);
    int count = scores.Count();
    while (count > ScoreLimit) {
        CDSChained* last = scores.CDSChain_GetChildAtIndex(--count);
        if (last == retained)
            retained = NULL;
        scores.RemoveListNode(last, true);
    }
    return retained;
}
// !FUNC 0x00409b10 END
